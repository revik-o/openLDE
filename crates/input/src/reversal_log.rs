use std::collections::VecDeque;
use std::time::Duration;

use crate::reversal::Reversal;

const CAPACITY: usize = 4;
const REVERSALS_TO_START: u32 = 4;
const IDLE_LIMIT: Duration = Duration::from_millis(250);
const SIZE_AT_START: f64 = 2.0;
const SIZE_PER_EXTRA_REVERSAL: f64 = 0.5;
const MAXIMUM_SIZE: f64 = 4.0;
const NORMAL_SIZE: f64 = 1.0;
const WINDOW: Duration = Duration::from_millis(800);
const MINIMUM_SPEED: f64 = 1200.0;

#[derive(Debug)]
pub(crate) struct ReversalLog {
    entries: VecDeque<Reversal>,
    shake_reversals: u32,
}

impl Default for ReversalLog {
    fn default() -> ReversalLog {
        ReversalLog {
            entries: VecDeque::with_capacity(CAPACITY),
            shake_reversals: 0,
        }
    }
}

impl ReversalLog {
    pub(crate) fn register(&mut self, reversal: Reversal) {
        if self.entries.len() == CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(reversal);
        if self.shake_reversals > 0 {
            self.shake_reversals += 1;
        } else if self.is_fast_enough_to_shake() {
            self.shake_reversals = REVERSALS_TO_START;
        }
    }

    pub(crate) fn end_idle_shake(&mut self, now: Duration) {
        if self.shake_reversals > 0 && self.is_idle(now) {
            self.shake_reversals = 0;
            self.entries.clear();
        }
    }

    pub(crate) fn target_size(&self, now: Duration) -> f64 {
        if self.shake_reversals == 0 || self.is_idle(now) {
            return NORMAL_SIZE;
        }
        let extra = self.shake_reversals.saturating_sub(REVERSALS_TO_START);
        (SIZE_AT_START + SIZE_PER_EXTRA_REVERSAL * f64::from(extra)).min(MAXIMUM_SIZE)
    }

    fn is_idle(&self, now: Duration) -> bool {
        self.entries
            .back()
            .is_some_and(|latest| now.saturating_sub(latest.time()) > IDLE_LIMIT)
    }

    fn is_fast_enough_to_shake(&self) -> bool {
        match (self.entries.front(), self.entries.back()) {
            (Some(first), Some(last)) if self.entries.len() == CAPACITY => {
                let span = last.time().saturating_sub(first.time());
                span <= WINDOW && last.path() - first.path() >= MINIMUM_SPEED * span.as_secs_f64()
            }
            _ => false,
        }
    }
}
