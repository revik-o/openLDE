use bon::Builder;
use smithay::backend::drm::{DrmEventMetadata, DrmEventTime};
use smithay::reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback::Kind;
use smithay::utils::{Monotonic, Time};

#[derive(Clone, Copy, Builder)]
pub(crate) struct PresentationTiming {
    time: Option<Time<Monotonic>>,
    sequence: u64,
    kind: Kind,
}

impl PresentationTiming {
    pub(crate) fn software() -> Self {
        Self::builder().sequence(0).kind(Kind::empty()).build()
    }

    pub(crate) fn vblank(metadata: Option<&DrmEventMetadata>) -> Self {
        let hardware_time = metadata.and_then(|metadata| match metadata.time {
            DrmEventTime::Monotonic(time) => Some(Time::from(time)),
            DrmEventTime::Realtime(_) => None,
        });
        let kind = if hardware_time.is_some() {
            Kind::Vsync | Kind::HwClock | Kind::HwCompletion
        } else {
            Kind::Vsync
        };
        Self::builder()
            .maybe_time(hardware_time)
            .sequence(metadata.map_or(0, |metadata| u64::from(metadata.sequence)))
            .kind(kind)
            .build()
    }

    pub(crate) fn resolve(self, now: Time<Monotonic>) -> (Time<Monotonic>, u64, Kind) {
        (self.time.unwrap_or(now), self.sequence, self.kind)
    }
}

#[cfg(test)]
mod tests;
