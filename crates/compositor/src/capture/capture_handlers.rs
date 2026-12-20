use std::mem::take;
use std::time::Duration;

use openlde_window_management::{OutputIdentifier, OutputLayout};
use smithay::output::{Output, WeakOutput};
use smithay::reexports::wayland_server::protocol::wl_shm::Format;
use smithay::utils::{Buffer as BufferCoordinates, IsAlive, Rectangle, Transform};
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
use crate::compositor_state::HeadlessState;
use crate::{CapturedFrame, CompositorError};

const OFFERED_FORMATS: [Format; 2] = [Format::Argb8888, Format::Xrgb8888];

impl ImageCaptureSourceHandler for HeadlessState {}

impl OutputCaptureSourceHandler for HeadlessState {
    fn output_capture_source_state(&mut self) -> &mut OutputCaptureSourceState {
        &mut self.image_capture.output_sources
    }

    fn output_source_created(&mut self, source: ImageCaptureSource, output: &Output) {
        source.user_data().insert_if_missing(|| output.downgrade());
    }
}

impl ImageCopyCaptureHandler for HeadlessState {
    fn image_copy_capture_state(&mut self) -> &mut ImageCopyCaptureState {
        &mut self.image_capture.copying
    }

    fn capture_constraints(&mut self, source: &ImageCaptureSource) -> Option<BufferConstraints> {
        self.constraints_of(source)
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
        let presented = Duration::from(self.clock.now());
        take(&mut self.image_capture.pending)
            .into_iter()
            .for_each(|capture| self.deliver_capture(capture, presented));
    }

    fn deliver_capture(&mut self, (session, frame): PendingCapture, presented: Duration) {
        match self.render_source(&session) {
            Ok(rendered) => match copy_into_buffer(&frame.buffer(), &rendered) {
                Ok(()) => frame.success(Transform::Normal, whole(&rendered), presented),
                Err(reason) => frame.fail(reason),
            },
            Err(_) => frame.fail(CaptureFailureReason::Unknown),
        }
    }

    fn render_source(&mut self, session: &SessionRef) -> Result<CapturedFrame, CompositorError> {
        let identifier = self
            .source_identifier(&session.source())
            .ok_or(CompositorError::Unavailable)?;
        if self.outputs.primary_identifier() == Some(identifier) {
            return self.render_offscreen();
        }
        let area = self
            .screen_area(identifier)
            .ok_or(CompositorError::Unavailable)?;
        let mut scene = self.scene();
        scene.pointer = scene.pointer.filter(|_| session.draw_cursor());
        self.offscreen.render_screen(&scene, area)
    }

    pub(crate) fn refresh_capture_constraints(&mut self) {
        let sessions = take(&mut self.image_capture.sessions);
        self.image_capture.sessions = sessions
            .into_iter()
            .filter(|session| self.refresh_session(session))
            .collect();
        self.image_capture
            .pending
            .retain(|(session, _)| session.alive());
    }

    fn refresh_session(&self, session: &Session) -> bool {
        self.constraints_of(&session.source())
            .inspect(|constraints| session.update_constraints(constraints.clone()))
            .is_some()
    }

    fn source_identifier(&self, source: &ImageCaptureSource) -> Option<OutputIdentifier> {
        let output = source.user_data().get::<WeakOutput>()?.upgrade()?;
        self.outputs.identifier_of(&output)
    }

    fn constraints_of(&self, source: &ImageCaptureSource) -> Option<BufferConstraints> {
        let identifier = self.source_identifier(source)?;
        let (width, height) = if self.outputs.primary_identifier() == Some(identifier) {
            let advertised = self.outputs.primary_area(OutputLayout::logical_geometry);
            self.offscreen.size(advertised)
        } else {
            let (_, size, _) = self.screen_area(identifier)?;
            (u32::try_from(size.w).ok()?, u32::try_from(size.h).ok()?)
        };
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
