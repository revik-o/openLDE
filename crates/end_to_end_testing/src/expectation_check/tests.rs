use crate::expected_value::ExpectedValue;
use crate::guest_report::GuestReport;
use crate::step::Step;

use super::check_step;

const LIGHT_BACKGROUND: &str = "#eef1f5";
const DARK_BACKGROUND: &str = "#1d2129";

fn background_step() -> Step {
    Step::Expect {
        property: "frame_uniform_colour".to_owned(),
        equals: ExpectedValue::Text("background".to_owned()),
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
    assert_eq!(check_background(DARK_BACKGROUND, "dark"), Ok(()));
    assert_eq!(check_background(LIGHT_BACKGROUND, "light"), Ok(()));
    assert!(check_background(DARK_BACKGROUND, "light").is_err());
    assert!(check_background(LIGHT_BACKGROUND, "dark").is_err());
}

#[test]
fn background_mismatch_names_both_colours() {
    let message = check_background(DARK_BACKGROUND, "light").unwrap_err();
    assert!(message.contains(LIGHT_BACKGROUND), "{message}");
    assert!(message.contains(DARK_BACKGROUND), "{message}");
}

#[test]
fn background_names_an_unsupported_theme() {
    let message = check_background(DARK_BACKGROUND, "sepia").unwrap_err();
    assert!(message.contains("unsupported theme \"sepia\""), "{message}");
}
