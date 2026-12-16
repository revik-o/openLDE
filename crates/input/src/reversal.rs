use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Reversal {
    time: Duration,
    path: f64,
}

impl Reversal {
    pub(crate) fn new(time: Duration, path: f64) -> Reversal {
        Reversal { time, path }
    }

    pub(crate) fn time(&self) -> Duration {
        self.time
    }

    pub(crate) fn path(&self) -> f64 {
        self.path
    }
}
