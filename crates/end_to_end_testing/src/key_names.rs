use evdev::KeyCode;

use crate::input_script_error::InputScriptError;
use crate::virtual_keyboard::LAST_KEY;

pub(crate) fn modifier_key(name: &str) -> Result<KeyCode, InputScriptError> {
    match name.to_ascii_lowercase().as_str() {
        "ctrl" => Ok(KeyCode::KEY_LEFTCTRL),
        "alt" => Ok(KeyCode::KEY_LEFTALT),
        "shift" => Ok(KeyCode::KEY_LEFTSHIFT),
        "super" => Ok(KeyCode::KEY_LEFTMETA),
        _ => Err(InputScriptError::UnknownKey(name.to_owned())),
    }
}

pub(crate) fn named_key(name: &str) -> Result<KeyCode, InputScriptError> {
    let lowered = name.to_ascii_lowercase();
    let canonical = match lowered.as_str() {
        "return" => "enter",
        "escape" => "esc",
        other => other,
    };
    format!("KEY_{}", canonical.to_ascii_uppercase())
        .parse::<KeyCode>()
        .map_err(|_| InputScriptError::UnknownKey(name.to_owned()))
        .and_then(|key| {
            (key.code() <= LAST_KEY)
                .then_some(key)
                .ok_or_else(|| InputScriptError::UndeclaredKey(name.to_owned()))
        })
}
