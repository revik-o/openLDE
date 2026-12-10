use std::collections::VecDeque;
use std::io::{Result as InputOutputResult, Write, copy};
use std::process::ChildStderr;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::spawn;
use std::time::Duration;

const KEPT_BYTES: usize = 64 * 1024;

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

#[derive(Debug)]
pub(crate) struct StandardErrorTail {
    bytes: SharedBytes,
    drained: Receiver<()>,
}

impl StandardErrorTail {
    pub(crate) fn drain(mut source: ChildStderr) -> Self {
        let bytes = SharedBytes::default();
        let mut writer = BoundedWriter(Arc::clone(&bytes));
        let (finished, drained) = channel();
        spawn(move || {
            let _ = copy(&mut source, &mut writer);
            drop(finished);
        });
        Self { bytes, drained }
    }

    pub(crate) fn closes_within(&self, bound: Duration) -> bool {
        self.drained.recv_timeout(bound) != Err(RecvTimeoutError::Timeout)
    }

    pub(crate) fn text(&self) -> String {
        let mut kept = self.bytes.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(kept.make_contiguous()).into_owned()
    }
}
