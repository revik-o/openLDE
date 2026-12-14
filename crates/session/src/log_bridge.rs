use std::collections::HashMap;
use std::mem::replace;
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};

use bon::Builder;
use log::{
    Level, LevelFilter as LogLevelFilter, Log, Metadata, Record, set_boxed_logger, set_max_level,
};
use tracing_log::LogTracer;

use crate::LoggingError;

const MAXIMUM_RECORD_KEYS: usize = 256;

#[derive(Builder)]
pub struct LogBridge {
    repeats_per_window: u32,
    window: Duration,
    #[builder(skip)]
    recent: Mutex<RecentRecords>,
    #[builder(skip)]
    tracer: LogTracer,
}

type RecordKey = (Level, String, String);

#[derive(Default)]
struct RecentRecords {
    windows: HashMap<RecordKey, RepeatWindow>,
    pruned_at: Option<Instant>,
}

#[derive(Builder)]
struct RepeatWindow {
    started_at: Instant,
    #[builder(skip)]
    forwarded: u32,
    #[builder(skip)]
    dropped: u32,
}

impl LogBridge {
    pub fn install(self) -> Result<(), LoggingError> {
        set_boxed_logger(Box::new(self))?;
        set_max_level(LogLevelFilter::Trace);
        Ok(())
    }

    fn admit(&self, key: RecordKey) -> Option<u32> {
        let mut recent = match self.recent.try_lock() {
            Ok(recent) => recent,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return Some(0),
        };
        recent.admit(key, self)
    }

    fn summarise(&self, target: &str, dropped: u32) {
        self.tracer.log(
            &Record::builder()
                .level(Level::Warn)
                .target(target)
                .args(format_args!(
                    "{dropped} repeats of the previous {target} record were dropped"
                ))
                .build(),
        );
    }
}

impl Log for LogBridge {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        self.tracer.enabled(metadata)
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let key = (
            record.level(),
            record.target().to_owned(),
            record.args().to_string(),
        );
        if let Some(dropped) = self.admit(key) {
            if dropped > 0 {
                self.summarise(record.target(), dropped);
            }
            self.tracer.log(record);
        }
    }

    fn flush(&self) {}
}

impl RecentRecords {
    fn admit(&mut self, key: RecordKey, bridge: &LogBridge) -> Option<u32> {
        let now = Instant::now();
        self.forget_quiet(now, bridge.window);
        if self.windows.len() >= MAXIMUM_RECORD_KEYS && !self.windows.contains_key(&key) {
            self.evict_earliest();
        }
        self.windows
            .entry(key)
            .or_insert_with(|| RepeatWindow::builder().started_at(now).build())
            .admit(now, bridge)
    }

    fn evict_earliest(&mut self) {
        let earliest = self
            .windows
            .iter()
            .min_by_key(|(_, window)| window.started_at)
            .map(|(key, _)| key.clone());
        if let Some(key) = earliest {
            self.windows.remove(&key);
        }
    }

    fn forget_quiet(&mut self, now: Instant, length: Duration) {
        let due = self
            .pruned_at
            .is_none_or(|pruned_at| now.duration_since(pruned_at) >= length);
        if due {
            self.pruned_at = Some(now);
            self.windows.retain(|_, window| {
                window.dropped > 0 || now.duration_since(window.started_at) < length
            });
        }
    }
}

impl RepeatWindow {
    fn admit(&mut self, now: Instant, bridge: &LogBridge) -> Option<u32> {
        let ended = now.duration_since(self.started_at) >= bridge.window;
        let dropped_before = if ended {
            replace(self, Self::builder().started_at(now).build()).dropped
        } else {
            0
        };
        if self.forwarded < bridge.repeats_per_window {
            self.forwarded += 1;
            Some(dropped_before)
        } else {
            self.dropped = self.dropped.saturating_add(1);
            None
        }
    }
}
