use std::time::Duration;

use crate::pointer_motion::PointerMotion;
use crate::reversal::Reversal;
use crate::reversal_log::ReversalLog;
use crate::stroke_tracker::StrokeTracker;

#[derive(Debug, Default)]
pub struct ShakeDetector {
    tracker: StrokeTracker,
    log: ReversalLog,
}

impl ShakeDetector {
    pub fn record(&mut self, motion: PointerMotion) -> f64 {
        let time = motion.time();
        self.log.end_idle_shake(time);
        if let Some(path) = self.tracker.follow(motion) {
            self.log.register(Reversal::new(time, path));
        }
        self.log.target_size(time)
    }

    pub fn target_size(&self, now: Duration) -> f64 {
        self.log.target_size(now)
    }
}
