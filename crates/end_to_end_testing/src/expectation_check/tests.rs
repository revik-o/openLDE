use openlde_theme::{ColourScheme, DesktopTokens};

use crate::expected_value::ExpectedValue;
use crate::guest_report::GuestReport;
use crate::step::Step;

use super::check_step;

const CHECK_SOURCE: &str = include_str!("../expectation_check.rs");

fn theme_background(scheme: ColourScheme) -> String {
    let colour = DesktopTokens::for_scheme(scheme).background();
    format!(
        "#{:02x}{:02x}{:02x}",
        colour.red(),
        colour.green(),
        colour.blue()
    )
}

fn background_step() -> Step {
    Step::Expect {
        property: "frame_uniform_colour".to_owned(),
        equals: ExpectedValue::Text("background".to_owned()),
        within_milliseconds: None,
    }
}

fn observed_report(observed: &str) -> GuestReport {
    let mut report = GuestReport::builder().build();
    report.record(0, ExpectedValue::Text(observed.to_owned()));
    report
}

fn check_background(observed: &str, theme: &str) -> Result<(), String> {
    check_step((0, &background_step()), &observed_report(observed), theme)
}

#[test]
fn background_resolves_for_each_theme() {
    let light = theme_background(ColourScheme::Light);
    let dark = theme_background(ColourScheme::Dark);
    assert_eq!(check_background(&dark, "dark"), Ok(()));
    assert_eq!(check_background(&light, "light"), Ok(()));
    assert!(check_background(&dark, "light").is_err());
    assert!(check_background(&light, "dark").is_err());
}

#[test]
fn background_check_holds_no_colour_literal_of_its_own() {
    [ColourScheme::Light, ColourScheme::Dark]
        .into_iter()
        .map(theme_background)
        .for_each(|colour| {
            assert!(
                !CHECK_SOURCE.contains(&colour),
                "expectation_check.rs still holds the literal {colour}"
            );
        });
}

#[test]
fn background_mismatch_names_both_colours() {
    let light = theme_background(ColourScheme::Light);
    let dark = theme_background(ColourScheme::Dark);
    let message = check_background(&dark, "light").unwrap_err();
    assert!(message.contains(&light), "{message}");
    assert!(message.contains(&dark), "{message}");
}

#[test]
fn background_names_an_unsupported_theme() {
    let dark = theme_background(ColourScheme::Dark);
    let message = check_background(&dark, "sepia").unwrap_err();
    assert!(message.contains("unsupported theme \"sepia\""), "{message}");
}
