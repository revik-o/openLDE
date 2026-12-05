use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};
use std::io::Error as IoError;

#[derive(Debug)]
pub struct LoggingError(IoError);

impl Display for LoggingError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        write!(
            formatter,
            "failed to initialize session logging: {}",
            self.0
        )
    }
}

impl Error for LoggingError {}

impl From<IoError> for LoggingError {
    fn from(error: IoError) -> Self {
        Self(error)
    }
}
