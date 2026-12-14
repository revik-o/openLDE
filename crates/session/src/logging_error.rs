use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};
use std::io::Error as IoError;

use log::SetLoggerError;

#[derive(Debug)]
pub struct LoggingError(Box<dyn Error + Send + Sync>);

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
        Self(Box::new(error))
    }
}

impl From<SetLoggerError> for LoggingError {
    fn from(error: SetLoggerError) -> Self {
        Self(Box::new(error))
    }
}
