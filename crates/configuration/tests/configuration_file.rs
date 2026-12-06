use openlde_configuration::{Configuration, ConfigurationProblem, ThemeChoice};
use tempfile::tempdir;

fn lines(entries: &[&str]) -> String {
    entries.join("\n")
}

#[test]
fn missing_file_gives_defaults() {
    let directory = tempdir().expect("temporary directory");
    let loaded = Configuration::load(&directory.path().join("openlde").join("config.toml"));

    assert!(loaded.problems.is_empty());
    assert_eq!(loaded.configuration.keyboard.layout, "us");
    assert_eq!(loaded.configuration.appearance.theme, ThemeChoice::Light);
    assert!(loaded.configuration.dock.auto_hide);
}

#[test]
fn invalid_value_reports_line_and_key() {
    let text = lines(&[
        "[appearance]",
        "",
        "theme = \"blue\"",
        "[keyboard]",
        "layout = \"de\"",
        "[dock]",
        "auto_hide = false",
    ]);

    let loaded = Configuration::from_toml(&text);

    assert!(
        matches!(
            loaded.problems.as_slice(),
            [ConfigurationProblem::InvalidValue { line: 3, key, .. }] if key == "appearance.theme"
        ),
        "problems were {:?}",
        loaded.problems
    );
    assert_eq!(loaded.configuration.appearance.theme, ThemeChoice::Light);
    assert_eq!(loaded.configuration.keyboard.layout, "de");
    assert!(!loaded.configuration.dock.auto_hide);
}

#[test]
fn unknown_key_is_reported_but_not_fatal() {
    let text = lines(&[
        "[dock]",
        "auto_hide = false",
        "colour = \"red\"",
        "[appearance]",
        "theme = \"dark\"",
    ]);

    let loaded = Configuration::from_toml(&text);

    assert!(
        matches!(
            loaded.problems.as_slice(),
            [ConfigurationProblem::UnknownKey { line: 3, key }] if key == "dock.colour"
        ),
        "problems were {:?}",
        loaded.problems
    );
    assert!(!loaded.configuration.dock.auto_hide);
    assert_eq!(loaded.configuration.appearance.theme, ThemeChoice::Dark);
}

#[test]
fn syntax_error_loses_only_its_line() {
    let text = lines(&[
        "[keyboard]",
        "layout = \"de\"",
        "[appearance]",
        "theme = dark",
        "[dock]",
        "auto_hide = false",
    ]);

    let loaded = Configuration::from_toml(&text);

    assert!(
        matches!(
            loaded.problems.as_slice(),
            [ConfigurationProblem::Syntax { line: 4, .. }]
        ),
        "problems were {:?}",
        loaded.problems
    );
    let configuration = loaded.configuration;
    assert_eq!(configuration.keyboard.layout, "de");
    assert!(!configuration.dock.auto_hide);
    assert_eq!(configuration.appearance.theme, ThemeChoice::Light);
}

#[test]
#[ignore = "T-2004: failing until implemented"]
fn duplicated_section_keeps_the_keys_of_both_copies() {
    let text = lines(&[
        "[keyboard]",
        "layout = \"de\"",
        "[keyboard]",
        "variant = \"nodeadkeys\"",
    ]);

    let loaded = Configuration::from_toml(&text);

    assert!(
        matches!(
            loaded.problems.as_slice(),
            [ConfigurationProblem::Syntax { line: 3, .. }]
        ),
        "problems were {:?}",
        loaded.problems
    );
    assert_eq!(loaded.configuration.keyboard.layout, "de");
    assert_eq!(loaded.configuration.keyboard.variant, "nodeadkeys");
}
