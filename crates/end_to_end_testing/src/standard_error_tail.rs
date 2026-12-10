use std::collections::VecDeque;
use std::fs::File;
use std::io::{Result as InputOutputResult, Write, copy};
use std::os::fd::OwnedFd;
use std::process::ChildStderr;
use std::slice::from_mut;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{sleep, spawn};
use std::time::Duration;

use bon::Builder;
use rustix::event::{PollFd, PollFlags, Timespec, poll};

const KEPT_BYTES: usize = 64 * 1024;
const ZERO_WAIT: Timespec = Timespec {
    tv_sec: 0,
    tv_nsec: 0,
};

type SharedBytes = Arc<Mutex<VecDeque<u8>>>;

struct BoundedWriter(SharedBytes);

impl Write for BoundedWriter {
    fn write(&mut self, written: &[u8]) -> InputOutputResult<usize> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.extend(written);
        let excess = kept.len().saturating_sub(KEPT_BYTES);
        kept.drain(..excess);
        Ok(written.len())
    }

    fn flush(&mut self) -> InputOutputResult<()> {
        Ok(())
    }
}

#[derive(Builder, Debug)]
pub(crate) struct StandardErrorTail {
    bytes: SharedBytes,
    drained: Receiver<()>,
    read_end: Arc<File>,
}

impl StandardErrorTail {
    pub(crate) fn drain_after(source: ChildStderr, delay: Duration) -> Self {
        let bytes = SharedBytes::default();
        let mut writer = BoundedWriter(Arc::clone(&bytes));
        let (finished, drained) = channel();
        let read_end = Arc::new(File::from(OwnedFd::from(source)));
        let thread_read_end = Arc::clone(&read_end);
        spawn(move || {
            if !delay.is_zero() {
                sleep(delay);
            }
            let mut reader = thread_read_end.as_ref();
            let _ = copy(&mut reader, &mut writer);
            drop(finished);
        });
        Self::builder()
            .bytes(bytes)
            .drained(drained)
            .read_end(read_end)
            .build()
    }

    pub(crate) fn closes_within(&self, bound: Duration) -> bool {
        self.drained.recv_timeout(bound) != Err(RecvTimeoutError::Timeout)
    }

    pub(crate) fn pipe_is_closed(&self) -> bool {
        let mut descriptor = PollFd::new(&self.read_end, PollFlags::empty());
        poll(from_mut(&mut descriptor), Some(&ZERO_WAIT)).is_ok()
            && descriptor.revents().contains(PollFlags::HUP)
    }

    pub(crate) fn text(&self) -> String {
        let mut kept = self.bytes.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(kept.make_contiguous()).into_owned()
    }
}
