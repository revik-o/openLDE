use std::io::Error as InputOutputError;

#[derive(Debug)]
pub enum NestedSessionError {
    InputOutput(InputOutputError),
    NotRunning,
    NoAnnouncement,
    TimedOut,
}

impl From<InputOutputError> for NestedSessionError {
    fn from(error: InputOutputError) -> Self {
        Self::InputOutput(error)
    }
}
