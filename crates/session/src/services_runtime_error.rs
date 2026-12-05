use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};
use std::io::Error as IoError;

#[derive(Debug)]
pub struct ServicesRuntimeError(IoError);

impl Display for ServicesRuntimeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str("failed to start the services runtime")
    }
}

impl Error for ServicesRuntimeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

impl From<IoError> for ServicesRuntimeError {
    fn from(error: IoError) -> Self {
        Self(error)
    }
}
