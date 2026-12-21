use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;

use crate::presentation_timing::PresentationTiming;

#[derive(Clone, Copy)]
pub(crate) enum DrmMessage {
    ContentChanged,
    FrameShown(CrtcHandle, PresentationTiming),
    FrameDue(CrtcHandle),
    RetryDue(CrtcHandle),
    SessionPaused,
    SessionActivated,
    ConnectorsChanged,
}
