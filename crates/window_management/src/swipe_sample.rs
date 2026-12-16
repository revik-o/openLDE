use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SwipeSample {
    time: Duration,
    position: f64,
}

impl SwipeSample {
    pub(crate) fn new(time: Duration, position: f64) -> SwipeSample {
        SwipeSample { time, position }
    }

    pub(crate) fn time(&self) -> Duration {
        self.time
    }

    pub(crate) fn position(&self) -> f64 {
        self.position
    }
}
