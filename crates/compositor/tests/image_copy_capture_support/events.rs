use std::collections::HashMap;

use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_output::WlOutput;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::ext::image_capture_source::v1::client::{
    ext_image_capture_source_v1::ExtImageCaptureSourceV1,
    ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
};
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_frame_v1::{
        Event as FrameEvent, ExtImageCopyCaptureFrameV1, FailureReason,
    },
    ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1,
    ext_image_copy_capture_session_v1::{Event as SessionEvent, ExtImageCopyCaptureSessionV1},
};

use super::{Constraints, DamageRegion, Finish};

#[derive(Builder)]
pub struct CaptureEvents {
    pub constraints: Constraints,
    pub constraints_complete: bool,
    #[builder(default)]
    pub finishes: HashMap<usize, Finish>,
    #[builder(default)]
    pub damage: HashMap<usize, Vec<DamageRegion>>,
}

delegate_noop!(CaptureEvents: ignore WlOutput);
delegate_noop!(CaptureEvents: ignore WlShm);
delegate_noop!(CaptureEvents: ignore WlShmPool);
delegate_noop!(CaptureEvents: ignore WlBuffer);
delegate_noop!(CaptureEvents: ignore ExtImageCaptureSourceV1);
delegate_noop!(CaptureEvents: ignore ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(CaptureEvents: ignore ExtImageCopyCaptureManagerV1);

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for CaptureEvents {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureSessionV1,
        event: SessionEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            SessionEvent::BufferSize { width, height } => {
                state.constraints.size = Some((width, height));
            }
            SessionEvent::ShmFormat { format } => {
                state.constraints.formats.extend(format.into_result().ok());
            }
            SessionEvent::Done => state.constraints_complete = true,
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, usize> for CaptureEvents {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureFrameV1,
        event: FrameEvent,
        slot: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            FrameEvent::Damage {
                x,
                y,
                width,
                height,
            } => state
                .damage
                .entry(*slot)
                .or_default()
                .push((x, y, width, height)),
            FrameEvent::Ready => {
                state.finishes.insert(*slot, Finish::Ready);
            }
            FrameEvent::Failed { reason } => {
                let reason = reason.into_result().unwrap_or(FailureReason::Unknown);
                state.finishes.insert(*slot, Finish::Failed(reason));
            }
            _ => {}
        }
    }
}
