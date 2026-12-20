use std::mem::take;
use std::time::Duration;

use openlde_window_management::OutputLayout;
use smithay::reexports::wayland_server::protocol::wl_shm::Format;
use smithay::utils::{Buffer as BufferCoordinates, Rectangle, Transform};
use smithay::wayland::image_capture_source::{
    ImageCaptureSource, ImageCaptureSourceHandler, OutputCaptureSourceHandler,
    OutputCaptureSourceState,
};
use smithay::wayland::image_copy_capture::{
    BufferConstraints, CaptureFailureReason, Frame, FrameRef, ImageCopyCaptureHandler,
    ImageCopyCaptureState, Session, SessionRef,
};

use super::image_capture::PendingCapture;
use super::shm_copy::copy_into_buffer;
use crate::CapturedFrame;
use crate::compositor_state::HeadlessState;

const OFFERED_FORMATS: [Format; 2] = [Format::Argb8888, Format::Xrgb8888];

impl ImageCaptureSourceHandler for HeadlessState {}

impl OutputCaptureSourceHandler for HeadlessState {
    fn output_capture_source_state(&mut self) -> &mut OutputCaptureSourceState {
        &mut self.image_capture.output_sources
    }
}

impl ImageCopyCaptureHandler for HeadlessState {
    fn image_copy_capture_state(&mut self) -> &mut ImageCopyCaptureState {
        &mut self.image_capture.copying
    }

    fn capture_constraints(&mut self, _source: &ImageCaptureSource) -> Option<BufferConstraints> {
        self.capture_constraints_now()
    }

    fn new_session(&mut self, session: Session) {
        self.image_capture.sessions.push(session);
    }

    fn frame(&mut self, session: &SessionRef, frame: Frame) {
        self.image_capture.pending.push((session.clone(), frame));
        self.answer_pending_captures();
    }

    fn frame_aborted(&mut self, frame: FrameRef) {
        self.image_capture
            .pending
            .retain(|(_, pending)| pending != &frame);
    }

    fn session_destroyed(&mut self, session: SessionRef) {
        self.image_capture
            .sessions
            .retain(|stored| stored != &session);
    }
}

impl HeadlessState {
    pub(crate) fn answer_pending_captures(&mut self) {
        if self.image_capture.pending.is_empty() || !self.title_bars.settled() {
            return;
        }
        let pending = take(&mut self.image_capture.pending);
        match self.render_offscreen() {
            Ok(rendered) => self.deliver_captures(pending, &rendered),
            Err(_) => pending
                .into_iter()
                .for_each(|(_, frame)| frame.fail(CaptureFailureReason::Unknown)),
        }
    }

    fn deliver_captures(&mut self, pending: Vec<PendingCapture>, rendered: &CapturedFrame) {
        let presented = Duration::from(self.clock.now());
        pending.into_iter().for_each(|(_, frame)| {
            match copy_into_buffer(&frame.buffer(), rendered) {
                Ok(()) => frame.success(Transform::Normal, whole(rendered), presented),
                Err(reason) => frame.fail(reason),
            }
        });
    }

    pub(crate) fn refresh_capture_constraints(&mut self) {
        if let Some(constraints) = self.capture_constraints_now() {
            self.image_capture
                .sessions
                .iter()
                .for_each(|session| session.update_constraints(constraints.clone()));
        }
    }

    fn capture_constraints_now(&self) -> Option<BufferConstraints> {
        let advertised = self.outputs.primary_area(OutputLayout::logical_geometry);
        let (width, height) = self.offscreen.size(advertised);
        let size = (i32::try_from(width).ok()?, i32::try_from(height).ok()?);
        Some(BufferConstraints {
            size: size.into(),
            shm: OFFERED_FORMATS.to_vec(),
            dma: None,
        })
    }
}

fn whole(rendered: &CapturedFrame) -> Vec<Rectangle<i32, BufferCoordinates>> {
    let size = (
        i32::try_from(rendered.width()).unwrap_or_default(),
        i32::try_from(rendered.height()).unwrap_or_default(),
    );
    vec![Rectangle::from_size(size.into())]
}
