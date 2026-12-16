use std::time::Duration;

use bon::Builder;
use tracing::info;

use crate::milliseconds_text::milliseconds_text;

#[derive(Builder, Clone, Copy, Debug, Eq, PartialEq)]
pub struct FramePercentiles {
    median: Duration,
    ninety_fifth: Duration,
    ninety_ninth: Duration,
    longest: Duration,
}

impl FramePercentiles {
    pub fn median(&self) -> Duration {
        self.median
    }

    pub fn ninety_fifth(&self) -> Duration {
        self.ninety_fifth
    }

    pub fn ninety_ninth(&self) -> Duration {
        self.ninety_ninth
    }

    pub fn longest(&self) -> Duration {
        self.longest
    }

    pub(crate) fn report(&self) {
        info!(
            median_milliseconds = %milliseconds_text(self.median),
            ninety_fifth_milliseconds = %milliseconds_text(self.ninety_fifth),
            ninety_ninth_milliseconds = %milliseconds_text(self.ninety_ninth),
            longest_milliseconds = %milliseconds_text(self.longest),
            "frame times"
        );
    }
}
