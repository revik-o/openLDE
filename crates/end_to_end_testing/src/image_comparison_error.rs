use std::io::Error as InputOutputError;

use png::{DecodingError, EncodingError};

#[derive(Debug)]
pub enum ImageComparisonError {
    InputOutput(InputOutputError),
    Decode(DecodingError),
    Encode(EncodingError),
    InvalidPixels,
    InvalidFileName,
}

impl From<InputOutputError> for ImageComparisonError {
    fn from(error: InputOutputError) -> Self {
        Self::InputOutput(error)
    }
}

impl From<DecodingError> for ImageComparisonError {
    fn from(error: DecodingError) -> Self {
        Self::Decode(error)
    }
}

impl From<EncodingError> for ImageComparisonError {
    fn from(error: EncodingError) -> Self {
        Self::Encode(error)
    }
}
