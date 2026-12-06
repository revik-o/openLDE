use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Debug, Default)]
pub(crate) struct LatestSerial {
    value: Arc<AtomicU32>,
}

impl LatestSerial {
    pub(crate) fn record(&self, serial: u32) {
        self.value.fetch_max(serial, Ordering::SeqCst);
    }

    pub(crate) fn get(&self) -> u32 {
        self.value.load(Ordering::SeqCst)
    }
}
