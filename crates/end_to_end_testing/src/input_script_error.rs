use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InputScriptError {
    UnmappedCharacter(char),
    UnknownKey(String),
    UnsupportedFingerCount(u8),
}

impl Display for InputScriptError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        match self {
            Self::UnmappedCharacter(character) => {
                write!(formatter, "no key types the character {character:?}")
            }
            Self::UnknownKey(name) => write!(formatter, "unknown key name {name}"),
            Self::UnsupportedFingerCount(count) => {
                write!(
                    formatter,
                    "a touchpad swipe uses one to five fingers, not {count}"
                )
            }
        }
    }
}

impl Error for InputScriptError {}
