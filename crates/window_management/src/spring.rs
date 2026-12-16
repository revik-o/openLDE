use std::time::Duration;

use bon::Builder;

const ANGULAR_FREQUENCY: f64 = 26.0;
const SETTLED_DISTANCE: f64 = 1e-4;
const SETTLED_SPEED: f64 = 1e-3;

#[derive(Builder, Clone, Copy, Debug)]
pub(crate) struct Spring {
    position: f64,
    velocity: f64,
    target: f64,
    start: Duration,
}

impl Spring {
    pub(crate) fn at_rest(position: f64) -> Spring {
        Spring::builder()
            .position(position)
            .velocity(0.0)
            .target(position)
            .start(Duration::ZERO)
            .build()
    }

    pub(crate) fn target(&self) -> f64 {
        self.target
    }

    pub(crate) fn position_at(&self, now: Duration) -> f64 {
        let (line, _, envelope) = self.terms(now);
        self.target + line * envelope
    }

    pub(crate) fn velocity_at(&self, now: Duration) -> f64 {
        let (line, rate, envelope) = self.terms(now);
        (rate - ANGULAR_FREQUENCY * line) * envelope
    }

    pub(crate) fn retarget(&self, target: f64, now: Duration) -> Spring {
        Spring::builder()
            .position(self.position_at(now))
            .velocity(self.velocity_at(now))
            .target(target)
            .start(now)
            .build()
    }

    pub(crate) fn is_settled(&self, now: Duration) -> bool {
        (self.position_at(now) - self.target).abs() < SETTLED_DISTANCE
            && self.velocity_at(now).abs() < SETTLED_SPEED
    }

    fn terms(&self, now: Duration) -> (f64, f64, f64) {
        let seconds = now.saturating_sub(self.start).as_secs_f64();
        let offset = self.position - self.target;
        let rate = self.velocity + ANGULAR_FREQUENCY * offset;
        (
            offset + rate * seconds,
            rate,
            (-ANGULAR_FREQUENCY * seconds).exp(),
        )
    }
}
