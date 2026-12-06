use std::fs::File;
use std::io::Write;
use std::os::fd::OwnedFd;

use bon::Builder;

#[derive(Builder, Debug)]
pub(crate) struct SourcePayload {
    mime_type: String,
    bytes: Vec<u8>,
}

impl SourcePayload {
    pub(crate) fn mime_type(&self) -> &str {
        &self.mime_type
    }

    pub(crate) fn deliver(&self, mime_type: &str, descriptor: OwnedFd) {
        if mime_type == self.mime_type {
            let _ = File::from(descriptor).write_all(&self.bytes);
        }
    }
}
