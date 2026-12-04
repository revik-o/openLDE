use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};

const USAGE_OPTIONS: &str =
    "[--nested | --headless | --drm] [--socket <name>] [--safe-mode] [--version] [--help]";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandLineError {
    UnknownOption(String),
    MissingSocketName,
}

impl CommandLineError {
    pub fn usage_text(&self) -> String {
        usage_text("openlde")
    }
}

pub(crate) fn usage_text(program_name: &str) -> String {
    format!("Usage: {program_name} {USAGE_OPTIONS}")
}

impl Display for CommandLineError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        match self {
            Self::UnknownOption(option) => {
                write!(
                    formatter,
                    "unknown option '{option}'. {}",
                    self.usage_text()
                )
            }
            Self::MissingSocketName => write!(
                formatter,
                "missing name after --socket. {}",
                self.usage_text()
            ),
        }
    }
}

impl Error for CommandLineError {}
