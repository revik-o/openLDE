use bon::Builder;
use smithay::reexports::wayland_server::DisplayHandle;
use smithay::wayland::image_capture_source::OutputCaptureSourceState;
use smithay::wayland::image_copy_capture::{Frame, ImageCopyCaptureState, Session, SessionRef};

use super::delivery_record::DeliveryRecord;
use crate::compositor_state::HeadlessState;

pub(crate) type PendingCapture = (SessionRef, Frame);

#[derive(Builder)]
pub(crate) struct ImageCapture {
    pub(super) output_sources: OutputCaptureSourceState,
    pub(super) copying: ImageCopyCaptureState,
    #[builder(default)]
    pub(super) sessions: Vec<Session>,
    #[builder(default)]
    pub(super) pending: Vec<PendingCapture>,
    #[builder(default)]
    pub(super) delivered: DeliveryRecord,
}

impl ImageCapture {
    pub(crate) fn new(display: &DisplayHandle) -> Self {
        Self::builder()
            .output_sources(OutputCaptureSourceState::new::<HeadlessState>(display))
            .copying(ImageCopyCaptureState::new::<HeadlessState>(display))
            .build()
    }
}
