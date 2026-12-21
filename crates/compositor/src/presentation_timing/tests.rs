use std::time::{Duration, UNIX_EPOCH};

use smithay::backend::drm::{DrmEventMetadata, DrmEventTime};
use smithay::utils::{Monotonic, Time};

use super::{Kind, PresentationTiming};

fn now() -> Time<Monotonic> {
    Time::from(Duration::from_millis(900))
}

fn metadata(time: DrmEventTime, sequence: u32) -> DrmEventMetadata {
    DrmEventMetadata { time, sequence }
}

#[test]
fn monotonic_vblank_time_is_a_hardware_clock() {
    let hardware_time = Time::from(Duration::from_millis(250));
    let vblank = metadata(DrmEventTime::Monotonic(Duration::from_millis(250)), 7);
    let resolved = PresentationTiming::vblank(Some(&vblank)).resolve(now());
    assert_eq!(
        resolved,
        (
            hardware_time,
            7,
            Kind::Vsync | Kind::HwClock | Kind::HwCompletion
        ),
        "a monotonic vblank time is the hardware clock and keeps its sequence"
    );
}

#[test]
fn realtime_or_missing_metadata_falls_back_to_now() {
    let realtime = metadata(
        DrmEventTime::Realtime(UNIX_EPOCH + Duration::from_millis(250)),
        5,
    );
    let resolved = (
        PresentationTiming::vblank(Some(&realtime)).resolve(now()),
        PresentationTiming::vblank(None).resolve(now()),
        PresentationTiming::software().resolve(now()),
    );
    assert_eq!(
        resolved,
        (
            (now(), 5, Kind::Vsync),
            (now(), 0, Kind::Vsync),
            (now(), 0, Kind::empty())
        ),
        "without a monotonic hardware time the frame is stamped now, and only software has no kind"
    );
}
