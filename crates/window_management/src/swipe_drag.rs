use std::collections::VecDeque;
use std::iter::once;
use std::time::Duration;

use bon::Builder;

use crate::rubber_band::{banded, banded_slope};
use crate::spring::Spring;
use crate::swipe_sample::SwipeSample;

const SAMPLE_COUNT: usize = 32;
const VELOCITY_WINDOW: Duration = Duration::from_millis(100);
const HALF_STEP: f64 = 0.5;
const FLICK_SPEED: f64 = 0.25;
const REST_TOLERANCE: f64 = 1e-3;

#[derive(Builder, Clone, Debug)]
pub(crate) struct SwipeDrag {
    lower: f64,
    upper: f64,
    latest: SwipeSample,
    history: VecDeque<SwipeSample>,
}

impl SwipeDrag {
    pub(crate) fn begin(position: f64, now: Duration) -> SwipeDrag {
        let at_rest = (position - position.round()).abs() < REST_TOLERANCE;
        let (lower, upper) = if at_rest {
            (position.round() - 1.0, position.round() + 1.0)
        } else {
            (position.floor(), position.floor() + 1.0)
        };
        SwipeDrag::builder()
            .lower(lower)
            .upper(upper)
            .latest(SwipeSample::new(now, position))
            .history(VecDeque::with_capacity(SAMPLE_COUNT))
            .build()
    }

    pub(crate) fn moved(&mut self, share: f64, now: Duration) {
        if !share.is_finite() {
            return;
        }
        if self.history.len() == SAMPLE_COUNT {
            self.history.pop_front();
        }
        self.history.push_back(self.latest);
        self.latest = SwipeSample::new(now, self.latest.position() + share);
    }

    pub(crate) fn shown_at(&self, now: Duration) -> f64 {
        banded(self.raw_at(now), self.bounds())
    }

    pub(crate) fn release(&self, now: Duration) -> Spring {
        let velocity = self.velocity(now);
        let slope = banded_slope(self.raw_at(now), self.bounds());
        Spring::builder()
            .position(self.shown_at(now))
            .velocity(slope * velocity)
            .target(self.target(self.latest.position(), velocity))
            .start(now)
            .build()
    }

    fn bounds(&self) -> (f64, f64) {
        (self.lower, self.upper)
    }

    fn target(&self, position: f64, velocity: f64) -> f64 {
        let wanted = if velocity >= FLICK_SPEED {
            position.floor() + 1.0
        } else if velocity <= -FLICK_SPEED {
            position.ceil() - 1.0
        } else {
            (position + HALF_STEP).floor()
        };
        wanted.clamp(self.lower, self.upper)
    }

    fn raw_at(&self, now: Duration) -> f64 {
        let latest = self.latest;
        let previous = self.history.back().copied().unwrap_or(latest);
        if now >= latest.time() || latest.time() <= previous.time() {
            return latest.position();
        }
        if now <= previous.time() {
            return previous.position();
        }
        let span = latest.time().saturating_sub(previous.time()).as_secs_f64();
        let fraction = now.saturating_sub(previous.time()).as_secs_f64() / span;
        previous.position() + (latest.position() - previous.position()) * fraction
    }

    fn velocity(&self, now: Duration) -> f64 {
        let latest = self.latest;
        let cutoff = now.saturating_sub(VELOCITY_WINDOW);
        let Some(first) = self
            .history
            .iter()
            .chain(once(&latest))
            .find(|sample| sample.time() >= cutoff)
        else {
            return 0.0;
        };
        let seconds = now.saturating_sub(first.time()).as_secs_f64();
        if seconds > 0.0 {
            (latest.position() - first.position()) / seconds
        } else {
            0.0
        }
    }
}
