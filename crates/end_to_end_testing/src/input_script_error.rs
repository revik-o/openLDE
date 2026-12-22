use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

#[derive(Clone, Debug, PartialEq)]
pub enum InputScriptError {
    UnmappedCharacter(char),
    UnknownKey(String),
    UnsupportedFingerCount(u8),
    UndeclaredKey(String),
    SwipeLeavesTouchpad {
        fingers: u8,
        delta_x: f64,
        delta_y: f64,
    },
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
            Self::UndeclaredKey(name) => write!(
                formatter,
                "the virtual keyboard does not declare key {name}"
            ),
            Self::SwipeLeavesTouchpad {
                fingers,
                delta_x,
                delta_y,
            } => {
                write!(
                    formatter,
                    "a swipe of {fingers} fingers by {delta_x}, {delta_y} leaves the touchpad"
                )
            }
        }
    }
}

impl Error for InputScriptError {}
