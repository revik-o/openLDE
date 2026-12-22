use openlde_end_to_end_testing::{InputScript, InputScriptError, Step, TimedInputEvent};

type KeyEvent = (u16, i32);

const EVENT_TYPE_KEY: u16 = 1;
const KEY_A: u16 = 30;
const KEY_T: u16 = 20;
const KEY_LEFTCTRL: u16 = 29;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_LEFTALT: u16 = 56;

fn type_text(text: &str) -> Step {
    Step::TypeText {
        text: text.to_owned(),
    }
}

fn key_events(step: &Step) -> Result<Vec<KeyEvent>, InputScriptError> {
    InputScript::from_step(step).map(|script| {
        script
            .events
            .iter()
            .filter(|event: &&TimedInputEvent| event.event_type == EVENT_TYPE_KEY)
            .map(|event| (event.code, event.value))
            .collect()
    })
}

#[test]
fn capital_letter_is_wrapped_in_shift() {
    assert_eq!(
        key_events(&type_text("A")).unwrap(),
        vec![
            (KEY_LEFTSHIFT, 1),
            (KEY_A, 1),
            (KEY_A, 0),
            (KEY_LEFTSHIFT, 0)
        ]
    );
}

#[test]
fn chord_presses_modifiers_and_releases_in_reverse() {
    assert_eq!(
        key_events(&Step::Key {
            chord: "ctrl+alt+t".to_owned(),
        })
        .unwrap(),
        vec![
            (KEY_LEFTCTRL, 1),
            (KEY_LEFTALT, 1),
            (KEY_T, 1),
            (KEY_T, 0),
            (KEY_LEFTALT, 0),
            (KEY_LEFTCTRL, 0)
        ]
    );
}

fn error_message(step: &Step) -> String {
    InputScript::from_step(step)
        .err()
        .map_or_else(|| "no error".to_owned(), |error| error.to_string())
}

#[test]
fn character_without_a_us_key_is_rejected_by_name() {
    let message = error_message(&type_text("é"));
    assert!(message.contains('é'), "message was {message}");
}

#[test]
fn unknown_key_name_is_rejected_by_name() {
    let message = error_message(&Step::Key {
        chord: "ctrl+nonsense".to_owned(),
    });
    assert!(message.contains("nonsense"), "message was {message}");
}

#[test]
fn key_the_keyboard_does_not_declare_is_refused() {
    let refused = InputScript::from_step(&Step::Key {
        chord: "fn".to_owned(),
    })
    .err();
    assert_eq!(
        refused,
        Some(InputScriptError::UndeclaredKey("fn".to_owned()))
    );
    let accepted = InputScript::from_step(&Step::Key {
        chord: "ctrl+alt+t".to_owned(),
    });
    assert!(accepted.is_ok(), "outcome was {:?}", accepted.err());
}
