use std::time::Duration;

use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, PartialEq)]
pub struct PointerMotion {
    delta_x: f64,
    delta_y: f64,
    time: Duration,
}

impl PointerMotion {
    pub fn delta_x(&self) -> f64 {
        self.delta_x
    }

    pub fn delta_y(&self) -> f64 {
        self.delta_y
    }

    pub fn time(&self) -> Duration {
        self.time
    }
}
