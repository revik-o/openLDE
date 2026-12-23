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
        within_milliseconds: None,
    }
}

#[test]
fn scenario_steps_parse_from_toml() {
    let text = scenario_text("boot_to_background").unwrap();
    let scenario = Scenario::from_toml(&text).unwrap();
    assert_eq!(scenario.name, "boot_to_background");
    assert_eq!(scenario.theme, "dark");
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

const SECOND_SWIPE_LINE: usize = 18;

fn two_swipes_scenario(first_release: bool) -> String {
    format!(
        "name = \"held_swipe\"
description = \"A second swipe after a held one\"
theme = \"light\"
output = {{ width = 1280, height = 800, scale = 1.0 }}

[[step]]
action = \"touchpad_swipe\"
fingers = 3
delta_x = -480.0
duration_milliseconds = 200
release = {first_release}

[[step]]
action = \"capture\"
name = \"between\"

[[step]]
action = \"touchpad_swipe\"
fingers = 3
delta_x = 480.0
duration_milliseconds = 200
"
    )
}

#[test]
fn swipe_after_a_held_swipe_is_rejected_with_its_line() {
    assert_eq!(
        Scenario::from_toml(&two_swipes_scenario(false)).err(),
        Some(ScenarioError::SwipeWhileFingersHeld {
            line: SECOND_SWIPE_LINE
        })
    );
    let released = Scenario::from_toml(&two_swipes_scenario(true));
    assert!(released.is_ok(), "outcome was {:?}", released.err());
}

const DEADLINE_LINE: usize = 14;

fn deadline_scenario(deadline: &str) -> String {
    format!(
        "name = \"deadline\"
description = \"An expectation with a deadline\"
theme = \"light\"
output = {{ width = 1280, height = 800, scale = 1.0 }}

[[step]]
action = \"launch\"
application = \"openlde\"

[[step]]
action = \"expect\"
property = \"process_running:foot\"
equals = true
{deadline}
"
    )
}

fn parsed_expectation(deadline: &str) -> Result<Option<Step>, ScenarioError> {
    Scenario::from_toml(&deadline_scenario(deadline))
        .map(|scenario| scenario.steps.into_iter().nth(1))
}

fn running_expectation(within_milliseconds: Option<u64>) -> Step {
    Step::Expect {
        property: "process_running:foot".to_owned(),
        equals: ExpectedValue::Boolean(true),
        within_milliseconds,
    }
}

#[test]
fn expect_with_a_deadline_parses() {
    assert_eq!(
        parsed_expectation("within_milliseconds = 10000"),
        Ok(Some(running_expectation(Some(10000))))
    );
    assert_eq!(parsed_expectation(""), Ok(Some(running_expectation(None))));
    assert_eq!(
        parsed_expectation("within_milliseconds = \"soon\""),
        Err(ScenarioError::WrongType {
            line: DEADLINE_LINE,
            field: "within_milliseconds".to_owned(),
        })
    );
}
