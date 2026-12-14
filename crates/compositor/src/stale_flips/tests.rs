use std::num::NonZeroU32;

use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;

use super::StaleFlips;

fn crtc(number: NonZeroU32) -> CrtcHandle {
    CrtcHandle::from(number)
}

#[test]
fn only_the_first_flip_after_a_screen_is_dropped_mid_flip_is_absorbed() {
    let mut flips = StaleFlips::default();
    flips.screen_dropped(crtc(NonZeroU32::MIN), true);
    assert_eq!(
        (
            flips.absorb(crtc(NonZeroU32::MIN)),
            flips.absorb(crtc(NonZeroU32::MIN))
        ),
        (true, false),
        "the dropped screen's notification must be absorbed, and only that one"
    );
}

#[test]
fn a_crtc_is_awaited_until_the_old_flip_has_arrived() {
    let mut flips = StaleFlips::default();
    flips.screen_dropped(crtc(NonZeroU32::MIN), true);
    let awaited_before = flips.is_awaited(crtc(NonZeroU32::MIN));
    flips.absorb(crtc(NonZeroU32::MIN));
    assert_eq!(
        (awaited_before, flips.is_awaited(crtc(NonZeroU32::MIN))),
        (true, false),
        "a new screen must wait for the old flip and may queue once it has arrived"
    );
}

#[test]
fn only_a_crtc_dropped_with_a_pending_flip_is_awaited() {
    let mut flips = StaleFlips::default();
    flips.screen_dropped(crtc(NonZeroU32::MIN), true);
    flips.screen_dropped(crtc(NonZeroU32::MAX), false);
    assert_eq!(
        (
            flips.is_awaited(crtc(NonZeroU32::MIN)),
            flips.is_awaited(crtc(NonZeroU32::MAX))
        ),
        (true, false),
        "the mark belongs to the CRTC whose flip was pending, not to any other"
    );
}

#[test]
fn dropping_a_screen_that_still_waits_keeps_the_crtc_awaited() {
    let mut flips = StaleFlips::default();
    flips.screen_dropped(crtc(NonZeroU32::MIN), true);
    flips.screen_dropped(crtc(NonZeroU32::MIN), false);
    assert!(
        flips.is_awaited(crtc(NonZeroU32::MIN)),
        "a second screen dropped before it queued a frame must not clear the mark"
    );
}
