use std::time::Duration;

use crate::spring::Spring;
use crate::swipe_drag::SwipeDrag;

#[derive(Clone, Debug)]
pub struct SwipeTransition {
    spring: Spring,
    drag: Option<SwipeDrag>,
}

impl Default for SwipeTransition {
    fn default() -> SwipeTransition {
        SwipeTransition::resting_at(0.0)
    }
}

impl SwipeTransition {
    fn resting_at(position: f64) -> SwipeTransition {
        let spring = Spring::at_rest(position);
        SwipeTransition { spring, drag: None }
    }

    pub fn begin(&mut self, now: Duration) {
        if self.drag.is_none() {
            self.drag = Some(SwipeDrag::begin(self.spring.position_at(now), now));
        }
    }

    pub fn travel(&mut self, share: f64, now: Duration) {
        self.drag.iter_mut().for_each(|drag| drag.moved(share, now));
    }

    pub fn release(&mut self, now: Duration) {
        if let Some(drag) = self.drag.take() {
            self.spring = drag.release(now);
        }
    }

    pub fn step_forward(&mut self, now: Duration) {
        self.step(1.0, now);
    }

    pub fn step_backward(&mut self, now: Duration) {
        self.step(-1.0, now);
    }

    pub fn shown(&self, now: Duration) -> f64 {
        self.drag
            .as_ref()
            .map_or_else(|| self.spring.position_at(now), |drag| drag.shown_at(now))
    }

    pub fn is_at_rest(&self, now: Duration) -> bool {
        self.drag.is_none() && self.spring.is_settled(now)
    }

    fn step(&mut self, steps: f64, now: Duration) {
        if self.drag.is_none() {
            self.spring = self.spring.retarget(self.spring.target() + steps, now);
        }
    }
}
