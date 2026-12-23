use std::fs::read_to_string;

use openlde_end_to_end_testing::{ExpectedValue, Scenario, ScenarioError, Step};

const SWIPE_WITHOUT_OPTIONAL_FIELDS: &str = r#"name = "swiping"
description = "A swipe that leaves out the optional fields"
theme = "light"
output = { width = 1280, height = 800, scale = 1.0 }

[[step]]
action = "touchpad_swipe"
fingers = 3
delta_x = -480.0
duration_milliseconds = 200

[[step]]
action = "key"
chord = "ctrl+alt+t"
"#;

const SWIPE_WITHOUT_FINGERS: &str = r#"name = "fingerless"
description = "A swipe without a finger count"
theme = "light"
output = { width = 1280, height = 800, scale = 1.0 }

[[step]]
action = "touchpad_swipe"
delta_x = -480.0
duration_milliseconds = 200
"#;

const SWIPE_WITHOUT_FINGERS_LINE: usize = 7;

#[test]
fn optional_swipe_fields_default_and_chords_parse() {
    let steps = Scenario::from_toml(SWIPE_WITHOUT_OPTIONAL_FIELDS).map(|scenario| scenario.steps);
    let expected = vec![
        Step::TouchpadSwipe {
            fingers: 3,
            delta_x: -480.0,
            delta_y: 0.0,
            duration_milliseconds: 200,
            release: true,
        },
        Step::Key {
            chord: "ctrl+alt+t".to_owned(),
        },
    ];
    assert_eq!(steps, Ok(expected));
}

#[test]
fn swipe_without_fingers_is_rejected_with_its_line() {
    let outcome = Scenario::from_toml(SWIPE_WITHOUT_FINGERS);
    assert_eq!(
        outcome.err(),
        Some(ScenarioError::MissingField {
            line: SWIPE_WITHOUT_FINGERS_LINE,
            field: "fingers".to_owned(),
        })
    );
}

#[test]
fn type_in_terminal_scenario_parses() {
    let text = read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/scenarios/type_in_terminal.toml"
    ))
    .unwrap();
    let steps = Scenario::from_toml(&text).map(|scenario| scenario.steps);
    let typed = Step::TypeText {
        text: "echo uinput > /mnt/output/typed_word.txt\n".to_owned(),
    };
    let size = Step::Expect {
        property: "touchpad_size_millimetres".to_owned(),
        equals: ExpectedValue::Text("100x70".to_owned()),
        within_milliseconds: None,
    };
    let contains_both = steps
        .as_ref()
        .is_ok_and(|steps| steps.contains(&typed) && steps.contains(&size));
    assert!(contains_both, "steps were {steps:?}");
}
