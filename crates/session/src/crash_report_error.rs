use std::error::Error;
use std::fmt::{Display, Formatter, Result as FormatResult};
use std::io::Error as IoError;

#[derive(Debug)]
pub struct CrashReportError(IoError);

impl Display for CrashReportError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        formatter.write_str("failed to write the crash report")
    }
}

impl Error for CrashReportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

impl From<IoError> for CrashReportError {
    fn from(error: IoError) -> Self {
        Self(error)
    }
}
