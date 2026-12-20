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
use crate::offscreen_output::OffscreenOutput;
use crate::scene::Scene;
use crate::{CapturedFrame, CompositorError};

type Damage = Vec<Rectangle<i32, BufferCoordinates>>;
type BatchKey = (Option<OutputIdentifier>, bool);
type Batch = (BatchKey, Vec<PendingCapture>);
type RenderedCapture = Result<(CapturedFrame, Damage), CompositorError>;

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
        let batches = take(&mut self.image_capture.pending)
            .into_iter()
            .map(|capture| (self.batch_key(&capture.0), capture))
            .fold(Vec::new(), group_by_key);
        batches
            .into_iter()
            .for_each(|batch| self.deliver_batch(batch, presented));
    }

    pub(crate) fn with_scene<Rendered>(
        &mut self,
        draw_cursor: bool,
        render: impl FnOnce(&mut OffscreenOutput, &Scene) -> Rendered,
    ) -> Rendered {
        let mut scene = Scene::assemble(
            (&self.windows, &self.title_bars, &self.shadows),
            &self.cursor,
            self.pointer_location,
        );
        scene.pointer = scene.pointer.filter(|_| draw_cursor);
        render(&mut self.offscreen, &scene)
    }

    fn batch_key(&self, session: &SessionRef) -> BatchKey {
        (
            self.source_identifier(&session.source()),
            session.draw_cursor(),
        )
    }

    fn deliver_batch(&mut self, (key, captures): Batch, presented: Duration) {
        let identifier = key.0;
        let previous = self.image_capture.delivered.take(identifier);
        let Ok((image, shared)) = self.render_batch(key) else {
            captures
                .into_iter()
                .for_each(|(_, frame)| frame.fail(CaptureFailureReason::Unknown));
            self.image_capture.delivered.store(identifier, &[]);
            return;
        };
        let delivered: Vec<SessionRef> = captures
            .into_iter()
            .filter_map(|(session, frame)| {
                let damage = damage_for(&previous, &session, (&image, &shared));
                deliver(frame, (&image, &damage), presented).then_some(session)
            })
            .collect();
        self.image_capture.delivered.store(identifier, &delivered);
    }

    fn render_batch(&mut self, (identifier, draw_cursor): BatchKey) -> RenderedCapture {
        let identifier = identifier.ok_or(CompositorError::Unavailable)?;
        if self.outputs.primary_identifier() == Some(identifier) {
            let rendered = self.render_offscreen_with_cursor(draw_cursor)?;
            let damage = whole(&rendered);
            return Ok((rendered, damage));
        }
        let area = self
            .screen_area(identifier)
            .ok_or(CompositorError::Unavailable)?;
        let rendered = self.with_scene(draw_cursor, |offscreen, scene| {
            offscreen.render_screen((identifier, area), scene)
        })?;
        let damage = changed(&rendered);
        Ok((rendered, damage))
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
        self.image_capture.delivered.prune();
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

fn deliver(frame: Frame, (image, damage): (&CapturedFrame, &Damage), presented: Duration) -> bool {
    match copy_into_buffer(&frame.buffer(), image) {
        Ok(()) => {
            frame.success(Transform::Normal, damage.clone(), presented);
            true
        }
        Err(reason) => {
            frame.fail(reason);
            false
        }
    }
}

fn damage_for(
    previous: &[SessionRef],
    session: &SessionRef,
    (image, shared): (&CapturedFrame, &Damage),
) -> Damage {
    if previous.contains(session) {
        shared.clone()
    } else {
        whole(image)
    }
}

fn group_by_key(mut batches: Vec<Batch>, (key, capture): (BatchKey, PendingCapture)) -> Vec<Batch> {
    match batches.iter_mut().find(|(known, _)| *known == key) {
        Some((_, captures)) => captures.push(capture),
        None => batches.push((key, vec![capture])),
    }
    batches
}

fn changed(rendered: &CapturedFrame) -> Damage {
    rendered
        .damage()
        .iter()
        .map(|region| {
            Rectangle::new(
                (region.x, region.y).into(),
                (region.width, region.height).into(),
            )
        })
        .collect()
}

fn whole(rendered: &CapturedFrame) -> Damage {
    let size = (
        i32::try_from(rendered.width()).unwrap_or_default(),
        i32::try_from(rendered.height()).unwrap_or_default(),
    );
    vec![Rectangle::from_size(size.into())]
}
