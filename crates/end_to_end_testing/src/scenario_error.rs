use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScenarioError {
    Syntax(String),
    UnknownAction { line: usize, action: String },
    MissingField { line: usize, field: String },
    WrongType { line: usize, field: String },
}

impl Display for ScenarioError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        match self {
            Self::Syntax(message) => write!(formatter, "invalid scenario file: {message}"),
            Self::UnknownAction { line, action } => {
                write!(formatter, "line {line}: unknown action {action}")
            }
            Self::MissingField { line, field } => {
                write!(formatter, "line {line}: missing field {field}")
            }
            Self::WrongType { line, field } => {
                write!(formatter, "line {line}: field {field} has the wrong type")
            }
        }
    }
}

impl Error for ScenarioError {}
