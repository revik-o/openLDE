use std::time::Instant;

use crate::interval_log::IntervalLog;

#[derive(Debug, Default)]
pub(crate) struct FrameLog {
    first: Option<Instant>,
    intervals: IntervalLog,
}

impl FrameLog {
    pub(crate) fn presented(&mut self, now: Instant) {
        self.intervals.record(now);
        self.first = self.first.or(Some(now));
    }

    pub(crate) fn first(&self) -> Option<Instant> {
        self.first
    }

    pub(crate) fn intervals(&self) -> &IntervalLog {
        &self.intervals
    }
}
