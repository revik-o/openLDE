use std::io::{Error as InputOutputError, ErrorKind};

use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_output::WlOutput;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::ext::image_capture_source::v1::client::ext_image_capture_source_v1::ExtImageCaptureSourceV1;
use wayland_protocols::ext::image_capture_source::v1::client::ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::{
    Event as FrameEvent, ExtImageCopyCaptureFrameV1, FailureReason,
};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_session_v1::{
    Event as SessionEvent, ExtImageCopyCaptureSessionV1,
};

use crate::test_client_error::TestClientError;

const PREFERRED_FORMATS: [Format; 2] = [Format::Argb8888, Format::Xrgb8888];

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub(crate) struct CaptureState {
    size: Option<(u32, u32)>,
    #[builder(default)]
    formats: Vec<Format>,
    #[builder(default)]
    pub(crate) constraints_done: bool,
    pub(crate) finish: Option<Result<(), FailureReason>>,
}

impl CaptureState {
    pub(crate) fn shape(&self) -> Result<(u32, u32, Format), TestClientError> {
        let (width, height) = self.size.ok_or(TestClientError::InvalidDimensions)?;
        let format = PREFERRED_FORMATS
            .into_iter()
            .find(|format| self.formats.contains(format))
            .ok_or_else(|| {
                TestClientError::InputOutput(InputOutputError::new(
                    ErrorKind::Unsupported,
                    "the output offers neither argb8888 nor xrgb8888",
                ))
            })?;
        Ok((width, height, format))
    }
}

delegate_noop!(CaptureState: ignore WlOutput);
delegate_noop!(CaptureState: ignore WlShm);
delegate_noop!(CaptureState: ignore WlShmPool);
delegate_noop!(CaptureState: ignore WlBuffer);
delegate_noop!(CaptureState: ignore ExtImageCaptureSourceV1);
delegate_noop!(CaptureState: ignore ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(CaptureState: ignore ExtImageCopyCaptureManagerV1);

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for CaptureState {
    fn event(
        state: &mut Self,
        _proxy: &ExtImageCopyCaptureSessionV1,
        event: SessionEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            SessionEvent::BufferSize { width, height } => state.size = Some((width, height)),
            SessionEvent::ShmFormat { format } => state.formats.extend(format.into_result().ok()),
            SessionEvent::Done => state.constraints_done = true,
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for CaptureState {
    fn event(
        state: &mut Self,
        _proxy: &ExtImageCopyCaptureFrameV1,
        event: FrameEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            FrameEvent::Ready => state.finish = Some(Ok(())),
            FrameEvent::Failed { reason } => {
                state.finish = Some(Err(reason.into_result().unwrap_or(FailureReason::Unknown)));
            }
            _ => {}
        }
    }
}
