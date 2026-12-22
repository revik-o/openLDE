use std::fs::read_to_string;
use std::io::Result as InputOutputResult;
use std::path::PathBuf;

use openlde_end_to_end_testing::{ExpectedValue, OutputSize, Scenario, ScenarioError, Step};

const UNKNOWN_ACTION_SCENARIO: &str = r#"name = "teleporting"
description = "A scenario with an action nobody knows"
theme = "light"
output = { width = 1280, height = 800, scale = 1.0 }

[[step]]
action = "launch"
application = "openlde"

[[step]]
action = "wait"
duration_milliseconds = 100

[[step]]
action = "teleport"
application = "openlde"
"#;

const UNKNOWN_ACTION_LINE: usize = 15;

fn scenario_text(name: &str) -> InputOutputResult<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/scenarios")
        .join(format!("{name}.toml"));
    read_to_string(path)
}

fn expect(property: &str, equals: ExpectedValue) -> Step {
    Step::Expect {
        property: property.to_owned(),
        equals,
    }
}

#[test]
fn scenario_steps_parse_from_toml() {
    let text = scenario_text("boot_to_background").unwrap();
    let scenario = Scenario::from_toml(&text).unwrap();
    assert_eq!(scenario.name, "boot_to_background");
    assert_eq!(scenario.theme, "light");
    assert_eq!(
        scenario.output,
        OutputSize::builder()
            .width(2560)
            .height(1080)
            .scale(2.0)
            .build()
    );
    let expected_steps = vec![
        expect(
            "active_session_seat",
            ExpectedValue::Text("seat0".to_owned()),
        ),
        Step::Launch {
            application: "openlde".to_owned(),
        },
        Step::Wait {
            duration_milliseconds: 5000,
        },
        Step::Capture {
            name: "background".to_owned(),
            expect_reference: None,
        },
        expect(
            "frame_uniform_colour",
            ExpectedValue::Text("background".to_owned()),
        ),
        expect("frame_size", ExpectedValue::Text("2560x1080".to_owned())),
        Step::Signal {
            application: "openlde".to_owned(),
            signal: "SIGTERM".to_owned(),
        },
        expect("process_exit_code", ExpectedValue::Integer(0)),
        expect("console_active", ExpectedValue::Boolean(true)),
    ];
    assert_eq!(scenario.steps, expected_steps);
}

#[test]
fn unknown_step_is_rejected_with_its_line() {
    let outcome = Scenario::from_toml(UNKNOWN_ACTION_SCENARIO);
    assert_eq!(
        outcome.err(),
        Some(ScenarioError::UnknownAction {
            line: UNKNOWN_ACTION_LINE,
            action: "teleport".to_owned(),
        })
    );
}
