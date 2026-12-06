use std::io::{PipeReader, Read, pipe};
use std::mem::take;
use std::slice::from_mut;
use std::time::Duration;

use rustix::event::{PollFd, PollFlags, Timespec, poll};

use crate::offered::Offered;

const CHUNK_SIZE: usize = 4096;

#[derive(Debug)]
pub(crate) struct Reception {
    reader: PipeReader,
    bytes: Vec<u8>,
}

impl Reception {
    pub(crate) fn start(offer: &impl Offered, mime_type: &str) -> Option<Self> {
        let (reader, writer) = pipe().ok()?;
        offer.request_receive(mime_type, &writer);
        Some(Self {
            reader,
            bytes: Vec::new(),
        })
    }

    pub(crate) fn collect(&mut self) -> Option<Vec<u8>> {
        while self.readable() {
            let mut chunk = [0_u8; CHUNK_SIZE];
            match self.reader.read(&mut chunk) {
                Ok(count) if count > 0 => self.bytes.extend(chunk.iter().take(count)),
                _ => return Some(take(&mut self.bytes)),
            }
        }
        None
    }

    fn readable(&self) -> bool {
        let mut descriptor = PollFd::new(&self.reader, PollFlags::IN);
        let immediately = Timespec::try_from(Duration::ZERO).ok();
        matches!(
            poll(from_mut(&mut descriptor), immediately.as_ref()),
            Ok(count) if count > 0
        )
    }
}
