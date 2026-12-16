use std::time::{Duration, Instant};

use tracing::info;

use crate::frame_log::FrameLog;
use crate::milliseconds_text::milliseconds_text;
use crate::{FramePercentiles, MemoryUsage};

#[derive(Debug)]
pub struct PerformanceProbe {
    started: Instant,
    frames: FrameLog,
}

impl PerformanceProbe {
    pub fn started_now() -> PerformanceProbe {
        PerformanceProbe::started_at(Instant::now())
    }

    pub fn started_at(started: Instant) -> PerformanceProbe {
        let frames = FrameLog::default();
        PerformanceProbe { started, frames }
    }

    pub fn frame_presented(&mut self, now: Instant) {
        self.frames.presented(now);
    }

    pub fn time_to_first_frame(&self) -> Option<Duration> {
        self.frames
            .first()
            .map(|first| first.saturating_duration_since(self.started))
    }

    pub fn frame_time_percentiles(&self) -> Option<FramePercentiles> {
        self.frames.intervals().percentiles()
    }

    pub fn report(&self) {
        self.report_first_frame();
        self.frame_time_percentiles()
            .iter()
            .for_each(FramePercentiles::report);
        report_memory();
    }

    fn report_first_frame(&self) {
        if let Some(elapsed) = self.time_to_first_frame() {
            info!(
                first_frame_milliseconds = %milliseconds_text(elapsed),
                "time to first frame"
            );
        }
    }
}

fn report_memory() {
    if let Some(memory) = MemoryUsage::of_process() {
        info!(
            resident_kibibytes = memory.resident_kibibytes(),
            peak_kibibytes = memory.peak_kibibytes(),
            "memory use"
        );
    }
}
