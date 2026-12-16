use std::time::Duration;

use bon::Builder;
use openlde_input::{PointerMotion, ShakeDetector};

const NORMAL_SIZE: f64 = 1.0;
const RESPONSE_SECONDS: f64 = 0.12;
const NATURAL_FREQUENCY: f64 = 2.0 / RESPONSE_SECONDS;
const SIZE_TOLERANCE: f64 = 0.001;
const VELOCITY_TOLERANCE: f64 = 0.01;

#[derive(Builder)]
pub(crate) struct CursorEnlargement {
    #[builder(default)]
    detector: ShakeDetector,
    #[builder(default = NORMAL_SIZE)]
    size: f64,
    #[builder(default)]
    velocity: f64,
    #[builder(default)]
    updated: Duration,
    #[builder(default = true)]
    settled: bool,
}

impl Default for CursorEnlargement {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl CursorEnlargement {
    pub(crate) fn record(&mut self, motion: PointerMotion) {
        let target = self.detector.record(motion);
        self.follow(motion.time(), target);
    }

    pub(crate) fn advance(&mut self, now: Duration) {
        let target = self.detector.target_size(now);
        self.follow(now, target);
    }

    pub(crate) fn size(&self) -> f64 {
        self.size
    }

    pub(crate) fn is_changing(&self) -> bool {
        !self.settled
    }

    pub(crate) fn needs_frames(&self) -> bool {
        !self.settled || self.size > NORMAL_SIZE
    }

    fn follow(&mut self, now: Duration, target: f64) {
        let elapsed = now.saturating_sub(self.updated).as_secs_f64();
        self.updated = self.updated.max(now);
        let (offset, velocity) = critically_damped((self.size - target, self.velocity), elapsed);
        self.settled = offset.abs() < SIZE_TOLERANCE && velocity.abs() < VELOCITY_TOLERANCE;
        if self.settled {
            self.size = target;
            self.velocity = 0.0;
        } else {
            self.size = target + offset;
            self.velocity = velocity;
        }
    }
}

fn critically_damped((offset, velocity): (f64, f64), elapsed: f64) -> (f64, f64) {
    let decay = (-NATURAL_FREQUENCY * elapsed).exp();
    let push = velocity + NATURAL_FREQUENCY * offset;
    (
        (offset + push * elapsed) * decay,
        (velocity - NATURAL_FREQUENCY * push * elapsed) * decay,
    )
}
