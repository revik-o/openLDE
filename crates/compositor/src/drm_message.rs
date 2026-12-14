use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;

#[derive(Clone, Copy)]
pub(crate) enum DrmMessage {
    ContentChanged,
    FrameShown(CrtcHandle),
    FrameDue(CrtcHandle),
    RetryDue(CrtcHandle),
    SessionPaused,
    SessionActivated,
    ConnectorsChanged,
}
