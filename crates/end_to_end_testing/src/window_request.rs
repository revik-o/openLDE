use std::io::{Error as InputOutputError, ErrorKind};

use bon::Builder;

use crate::Colour;
use crate::decoration_preference::DecorationPreference;
use crate::test_client_error::TestClientError;

const MESSAGE_HEADER_BYTES: usize = 8;
const STRING_LENGTH_BYTES: usize = 4;
const WORD_BYTES: usize = 4;
const MAXIMUM_REQUEST_BYTES: usize = 4096;

#[derive(Builder)]
pub struct WindowRequest {
    #[builder(into)]
    title: String,
    #[builder(into)]
    application_identifier: String,
    width: u32,
    height: u32,
    colour: Colour,
    #[builder(default)]
    opaque_buffer: bool,
    #[builder(default)]
    decoration: DecorationPreference,
}

impl WindowRequest {
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn application_identifier(&self) -> &str {
        &self.application_identifier
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn colour(&self) -> Colour {
        self.colour
    }

    pub fn opaque_buffer(&self) -> bool {
        self.opaque_buffer
    }

    pub fn decoration(&self) -> DecorationPreference {
        self.decoration
    }

    pub(crate) fn validate(&self) -> Result<(), TestClientError> {
        [self.title(), self.application_identifier()]
            .into_iter()
            .all(fits_one_string_request)
            .then_some(())
            .ok_or_else(|| {
                TestClientError::InputOutput(InputOutputError::new(
                    ErrorKind::InvalidInput,
                    "window title and application identifier must not contain a NUL character and must fit in one Wayland request",
                ))
            })
    }
}

fn fits_one_string_request(text: &str) -> bool {
    !text.contains('\0')
        && text
            .len()
            .checked_add(1)
            .and_then(|terminated| terminated.checked_next_multiple_of(WORD_BYTES))
            .and_then(|padded| padded.checked_add(MESSAGE_HEADER_BYTES + STRING_LENGTH_BYTES))
            .is_some_and(|encoded| encoded <= MAXIMUM_REQUEST_BYTES)
}
