use evdev::KeyCode;

use crate::character_keys::character_key;
use crate::input_events::{RawEvent, frame, key_event};
use crate::input_script_error::InputScriptError;
use crate::key_names::{modifier_key, named_key};
use crate::timed_input_event::TimedInputEvent;

const KEY_INTERVAL_MICROSECONDS: u64 = 10_000;

fn strokes(modifiers: &[KeyCode], key: KeyCode) -> Vec<RawEvent> {
    modifiers
        .iter()
        .map(|modifier| key_event(*modifier, 1))
        .chain([key_event(key, 1), key_event(key, 0)])
        .chain(
            modifiers
                .iter()
                .rev()
                .map(|modifier| key_event(*modifier, 0)),
        )
        .collect()
}

fn spaced(events: impl IntoIterator<Item = RawEvent>) -> Vec<TimedInputEvent> {
    events
        .into_iter()
        .zip(0_u64..)
        .flat_map(|(event, index)| frame(index * KEY_INTERVAL_MICROSECONDS, [event]))
        .collect()
}

fn character_strokes(character: char) -> Result<Vec<RawEvent>, InputScriptError> {
    character_key(character).map(|mapped| {
        let modifiers: Vec<KeyCode> = mapped
            .shifted
            .then_some(KeyCode::KEY_LEFTSHIFT)
            .into_iter()
            .collect();
        strokes(&modifiers, mapped.key)
    })
}

pub(crate) fn text_events(text: &str) -> Result<Vec<TimedInputEvent>, InputScriptError> {
    text.chars()
        .map(character_strokes)
        .collect::<Result<Vec<_>, _>>()
        .map(|groups| spaced(groups.into_iter().flatten()))
}

pub(crate) fn chord_events(chord: &str) -> Result<Vec<TimedInputEvent>, InputScriptError> {
    let names: Vec<&str> = chord.split('+').collect();
    let (key_name, modifier_names) = names
        .split_last()
        .ok_or_else(|| InputScriptError::UnknownKey(chord.to_owned()))?;
    let modifiers = modifier_names
        .iter()
        .map(|name| modifier_key(name))
        .collect::<Result<Vec<_>, _>>()?;
    named_key(key_name).map(|key| spaced(strokes(&modifiers, key)))
}
