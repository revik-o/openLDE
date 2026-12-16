use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::FramePercentiles;

const CAPACITY: usize = 8192;
const MEDIAN: usize = 50;
const NINETY_FIFTH: usize = 95;
const NINETY_NINTH: usize = 99;

#[derive(Debug)]
pub(crate) struct IntervalLog {
    last: Option<Instant>,
    entries: VecDeque<Duration>,
}

impl Default for IntervalLog {
    fn default() -> IntervalLog {
        IntervalLog {
            last: None,
            entries: VecDeque::with_capacity(CAPACITY),
        }
    }
}

impl IntervalLog {
    pub(crate) fn record(&mut self, now: Instant) {
        if let Some(last) = self.last.replace(now) {
            if self.entries.len() == CAPACITY {
                self.entries.pop_front();
            }
            self.entries.push_back(now.saturating_duration_since(last));
        }
    }

    pub(crate) fn percentiles(&self) -> Option<FramePercentiles> {
        let mut sorted: Vec<Duration> = self.entries.iter().copied().collect();
        sorted.sort_unstable();
        Some(
            FramePercentiles::builder()
                .median(nearest_rank(&sorted, MEDIAN)?)
                .ninety_fifth(nearest_rank(&sorted, NINETY_FIFTH)?)
                .ninety_ninth(nearest_rank(&sorted, NINETY_NINTH)?)
                .longest(sorted.last().copied()?)
                .build(),
        )
    }
}

fn nearest_rank(sorted: &[Duration], percent: usize) -> Option<Duration> {
    let rank = sorted.len().saturating_mul(percent).div_ceil(100);
    sorted.get(rank.saturating_sub(1)).copied()
}
