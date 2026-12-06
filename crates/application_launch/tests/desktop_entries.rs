use std::path::PathBuf;

use openlde_application_launch::{DesktopEntry, ExecuteError, Locale};
use proptest::prelude::*;

const IDENTIFIER: &str = "/usr/share/applications/sample.desktop";
const FIXTURE_FAILURE: &str = "fixture must parse";

type Case = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

fn execute_text(execute: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Sample Application\nIcon=sample-icon\nExec={execute}\n"
    )
}

fn expected_words(expected: &[&str]) -> Vec<String> {
    expected.iter().map(ToString::to_string).collect()
}

fn file_cases() -> [Case; 9] {
    [
        ("sample %f", &["/tmp/a b.txt"], &["sample", "/tmp/a b.txt"]),
        ("sample %f", &[], &["sample"]),
        (
            "sample %F",
            &["/tmp/one", "/tmp/two"],
            &["sample", "/tmp/one", "/tmp/two"],
        ),
        ("sample %F", &[], &["sample"]),
        (
            "sample %u",
            &["/tmp/a b.txt"],
            &["sample", "file:///tmp/a%20b.txt"],
        ),
        (
            "sample %U",
            &["/tmp/one", "/tmp/two"],
            &["sample", "file:///tmp/one", "file:///tmp/two"],
        ),
        ("sample %i", &[], &["sample", "--icon", "sample-icon"]),
        ("sample %c", &[], &["sample", "Sample Application"]),
        ("sample %k", &[], &["sample", IDENTIFIER]),
    ]
}

fn literal_cases() -> [Case; 5] {
    [
        ("sample 100%%", &[], &["sample", "100%"]),
        ("sample %d %D %n %N %v %m end", &[], &["sample", "end"]),
        (
            r#""/opt/my app/run" --title "say \\"hi\\"""#,
            &[],
            &["/opt/my app/run", "--title", "say \"hi\""],
        ),
        ("sample   spaced    out", &[], &["sample", "spaced", "out"]),
        (r#"sample """#, &[], &["sample", ""]),
    ]
}

#[test]
fn localized_name_follows_locale() {
    let entry = DesktopEntry::parse(
        "[Desktop Entry]\nType=Application\nName=default\nName[de]=lang\nName[de@euro]=modifier\n\
         Name[de_AT]=country\nName[de_AT@euro]=country modifier\n",
        IDENTIFIER,
    )
    .expect(FIXTURE_FAILURE);
    let expectations = [
        ("de_AT.UTF-8@euro", "country modifier"),
        ("de_AT@euro", "country modifier"),
        ("de_AT", "country"),
        ("de_DE@euro", "modifier"),
        ("de@euro", "modifier"),
        ("de_DE", "lang"),
        ("de", "lang"),
        ("fr_FR@euro", "default"),
        ("", "default"),
    ];
    for (text, expected) in expectations {
        assert_eq!(
            entry.name(&Locale::parse(text)),
            expected,
            "locale {text:?} must pick {expected:?}"
        );
    }
}

#[test]
fn country_beats_modifier_in_localized_name() {
    let entry = DesktopEntry::parse(
        "[Desktop Entry]\nType=Application\nName=default\nName[de_AT]=country\nName[de@euro]=modifier\n",
        IDENTIFIER,
    )
    .expect(FIXTURE_FAILURE);
    assert_eq!(
        entry.name(&Locale::parse("de_AT@euro")),
        "country",
        "lang_COUNTRY must win over lang@MODIFIER"
    );
}

#[test]
#[ignore = "T-2015: failing until implemented"]
fn empty_icon_is_no_icon() {
    let entry = DesktopEntry::parse(
        "[Desktop Entry]\nType=Application\nName=Sample\nIcon=\nExec=sample %i\n",
        IDENTIFIER,
    )
    .expect(FIXTURE_FAILURE);
    assert_eq!(entry.icon(), None, "an empty Icon= must be no icon");
    assert_eq!(
        entry.command_line(&[]),
        Ok(expected_words(&["sample"])),
        "%i must expand to nothing for an empty Icon="
    );
}

#[test]
#[ignore = "T-2015: failing until implemented"]
fn execute_without_words_is_missing_execute() {
    for execute in ["", "   ", "%f", "%F", "%d %D"] {
        let entry = DesktopEntry::parse(&execute_text(execute), IDENTIFIER).expect(FIXTURE_FAILURE);
        assert_eq!(
            entry.command_line(&[]),
            Err(ExecuteError::MissingExecute),
            "Exec={execute:?} leaves no words and must be MissingExecute"
        );
    }
}

#[test]
fn execute_field_codes_are_expanded() {
    for (execute, files, expected) in file_cases().into_iter().chain(literal_cases()) {
        let entry = DesktopEntry::parse(&execute_text(execute), IDENTIFIER).expect(FIXTURE_FAILURE);
        let paths: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        assert_eq!(
            entry.command_line(&paths),
            Ok(expected_words(expected)),
            "Exec={execute} with files {files:?}"
        );
    }
    let unterminated = DesktopEntry::parse(&execute_text(r#"sample "unterminated"#), IDENTIFIER)
        .expect(FIXTURE_FAILURE);
    assert_eq!(
        unterminated.command_line(&[]),
        Err(ExecuteError::UnterminatedQuote),
        "an unterminated quote must be an ExecuteError"
    );
}

#[test]
fn hidden_entries_are_skipped() {
    let header = "[Desktop Entry]\nName=Sample\n";
    let cases = [
        ("Type=Application\nHidden=true\n", true),
        ("Type=Application\nNoDisplay=true\n", true),
        ("Type=Link\nURL=https://example.org\n", true),
        ("Type=Directory\n", true),
        ("Type=Application\nHidden=false\nNoDisplay=false\n", false),
        ("Type=Application\nExec=sample\n", false),
    ];
    for (body, expected) in cases {
        let entry =
            DesktopEntry::parse(&format!("{header}{body}"), IDENTIFIER).expect(FIXTURE_FAILURE);
        assert_eq!(
            entry.is_hidden(),
            expected,
            "entry with {body:?} must report hidden = {expected}"
        );
    }
}

fn arbitrary_text() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "(\\[Desktop Entry\\]\n)?([A-Za-z\\[\\]_@]{0,12}=[ -~]{0,30}\n){0,6}",
        "\\[Desktop Entry\\]\nName=x\nExec=[ -~]{0,40}\n",
    ]
}

#[test]
fn parser_never_panics_on_arbitrary_input() {
    let locale = Locale::parse("de_AT.UTF-8@euro");
    let files = [PathBuf::from("/tmp/a b.txt")];
    proptest!(|(text in arbitrary_text())| {
        if let Ok(entry) = DesktopEntry::parse(&text, IDENTIFIER) {
            entry.name(&locale);
            entry.generic_name(&locale);
            entry.comment(&locale);
            entry.icon();
            entry.categories();
            entry.keywords(&locale);
            entry.is_hidden();
            let _ = entry.command_line(&files);
        }
    });
    let entry = DesktopEntry::parse(
        "[Desktop Entry]\nType=Application\nName=Sample\nExec=sample\n",
        IDENTIFIER,
    )
    .expect(FIXTURE_FAILURE);
    assert_eq!(
        entry.name(&locale),
        "Sample",
        "a well formed entry must still parse after the property run"
    );
}
