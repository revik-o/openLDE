use std::fmt::Debug;
use std::mem::take;

use bon::Builder;
use openlde_window_management::{OutputIdentifier, OutputRecord, WindowIdentifier};
use smithay::backend::drm::compositor::{FrameFlags, RenderFrameResult};
use smithay::backend::renderer::Color32F;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::output::Mode as OutputMode;
use smithay::reexports::drm::control::Mode as DisplayMode;
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use tracing::{info, warn};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::drm_connectors::ConnectedConnector;
use crate::drm_graphics::DrmGraphics;
use crate::frame_retry::FrameRetry;
use crate::presentation_timing::PresentationTiming;
use crate::render_list::screen_list;
use crate::scanout_candidate::scanout_flags;
use crate::screen_bounds::ScreenBounds;
use crate::screen_compositor::{ScreenCompositor, scale_of_mode, screen_compositor};

const MODE_ATTEMPTS: usize = 4;

pub(crate) type LitScreen = (DrmScreen, OutputRecord);

#[derive(Clone, Copy)]
pub(crate) enum FollowUp {
    Idle,
    Redraw,
    EstimateFrame,
    Retry,
}

#[derive(Clone, Copy)]
enum Drawn {
    Queued,
    Unchanged,
}

#[derive(Builder)]
pub(crate) struct DrmScreen {
    compositor: ScreenCompositor,
    connector_identity: String,
    identifier: OutputIdentifier,
    background: Color32F,
    scale: f64,
    #[builder(default)]
    flip_pending: bool,
    #[builder(default)]
    redraw_wanted: bool,
    #[builder(default)]
    feedback_queued: bool,
    shown_states: Option<RenderElementStates>,
    scanout: Option<WindowIdentifier>,
    #[builder(default)]
    retry: FrameRetry,
}

impl DrmScreen {
    pub(crate) fn light(
        graphics: &mut DrmGraphics,
        connected: &ConnectedConnector,
        (crtc, identifier, background): (CrtcHandle, OutputIdentifier, Color32F),
    ) -> Result<LitScreen, CompositorError> {
        let name = connected.name();
        let (screen, mode) = connected
            .modes
            .iter()
            .take(MODE_ATTEMPTS)
            .find_map(|mode| {
                screen_compositor(graphics, connected, (crtc, *mode))
                    .and_then(|compositor| {
                        let looks = (identifier, background, scale_of_mode(*mode));
                        Self::first_frame(graphics, (compositor, connected.identity()), looks)
                    })
                    .inspect_err(|error| {
                        warn!(connector = %name, ?mode, ?error, "DRM mode refused");
                    })
                    .ok()
                    .map(|screen| (screen, *mode))
            })
            .ok_or(CompositorError::Unavailable)?;
        let record = screen.record(name, mode);
        Ok((screen, record))
    }

    fn record(&self, name: String, mode: DisplayMode) -> OutputRecord {
        let (width, height) = mode.size();
        let refresh = OutputMode::from(mode).refresh;
        info!(
            "{name}: {width}x{height} at {:.3} Hz, scale {}",
            f64::from(refresh) / 1000.0,
            self.scale
        );
        OutputRecord::builder()
            .identifier(self.identifier)
            .name(name)
            .pixel_width(u32::from(width))
            .pixel_height(u32::from(height))
            .refresh_millihertz(u32::try_from(refresh).unwrap_or(60_000))
            .scale(self.scale)
            .build()
    }

    fn first_frame(
        graphics: &mut DrmGraphics,
        (compositor, connector_identity): (ScreenCompositor, String),
        (identifier, background, scale): (OutputIdentifier, Color32F, f64),
    ) -> Result<Self, CompositorError> {
        let mut screen = Self::builder()
            .compositor(compositor)
            .connector_identity(connector_identity)
            .identifier(identifier)
            .background(background)
            .scale(scale)
            .build();
        screen.draw(graphics, None)?;
        Ok(screen)
    }

    pub(crate) fn crtc(&self) -> CrtcHandle {
        self.compositor.crtc()
    }

    pub(crate) fn connector_identity(&self) -> &str {
        &self.connector_identity
    }

    pub(crate) fn identifier(&self) -> OutputIdentifier {
        self.identifier
    }

    pub(crate) fn flip_pending(&self) -> bool {
        self.flip_pending
    }

    pub(crate) fn request_redraw(
        &mut self,
        graphics: &mut DrmGraphics,
        state: &HeadlessState,
    ) -> Result<FollowUp, CompositorError> {
        if self.retry.is_pending() {
            return Ok(FollowUp::Idle);
        }
        if self.flip_pending {
            self.redraw_wanted = true;
            return Ok(FollowUp::Idle);
        }
        match self.draw(graphics, Some(state)) {
            Ok(Drawn::Queued) => Ok(FollowUp::Idle),
            Ok(Drawn::Unchanged) => {
                self.retry.succeeded();
                Ok(FollowUp::EstimateFrame)
            }
            Err(error) => self.retry_after(error),
        }
    }

    pub(crate) fn frame_shown(
        &mut self,
        state: &mut HeadlessState,
        timing: PresentationTiming,
    ) -> Result<FollowUp, CompositorError> {
        if take(&mut self.flip_pending) {
            match self.compositor.frame_submitted() {
                Ok(feedback) => feedback.flatten().into_iter().for_each(|feedback| {
                    state.report_presented((self.identifier, feedback), timing);
                }),
                Err(error) => return self.retry_after(reported(error)),
            }
            self.retry.succeeded();
        }
        self.frame_due(state);
        Ok(if take(&mut self.redraw_wanted) {
            FollowUp::Redraw
        } else {
            FollowUp::Idle
        })
    }

    pub(crate) fn frame_due(&mut self, state: &mut HeadlessState) {
        if self.flip_pending {
            return;
        }
        if let Some(states) = self.shown_states.take() {
            if take(&mut self.feedback_queued) {
                state.finish_frame(&states, self.identifier);
            } else {
                state.send_frame_feedback(&states, self.identifier);
            }
        }
    }

    pub(crate) fn retry_due(&mut self) -> Result<FollowUp, CompositorError> {
        if !self.retry.take_pending() {
            return Ok(FollowUp::Idle);
        }
        self.reset_compositor(FollowUp::Redraw)
    }

    pub(crate) fn reset(&mut self) -> Result<FollowUp, CompositorError> {
        self.flip_pending = false;
        self.redraw_wanted = false;
        self.feedback_queued = false;
        self.retry = FrameRetry::default();
        self.reset_compositor(FollowUp::Idle)
    }

    fn reset_compositor(&mut self, then: FollowUp) -> Result<FollowUp, CompositorError> {
        match self.compositor.reset_state() {
            Ok(()) => Ok(then),
            Err(error) => self.retry_after(reported(error)),
        }
    }

    fn retry_after(&mut self, error: CompositorError) -> Result<FollowUp, CompositorError> {
        self.retry.failed(error)?;
        self.shown_states = None;
        self.feedback_queued = false;
        Ok(FollowUp::Retry)
    }

    fn draw(
        &mut self,
        graphics: &mut DrmGraphics,
        state: Option<&HeadlessState>,
    ) -> Result<Drawn, CompositorError> {
        let (is_empty, states) = self.render(graphics, state)?;
        let feedback = state
            .filter(|_| !is_empty)
            .and_then(|state| state.take_presentation_feedback(&states, self.identifier));
        self.feedback_queued = feedback.is_some();
        self.shown_states = Some(states);
        if is_empty {
            return Ok(Drawn::Unchanged);
        }
        self.compositor.queue_frame(feedback).map_err(reported)?;
        self.flip_pending = true;
        Ok(Drawn::Queued)
    }

    fn screen_bounds(&self, state: &HeadlessState) -> ScreenBounds {
        let origin = state
            .outputs
            .logical_origin(self.identifier)
            .unwrap_or_default();
        let (width, height) = self.compositor.pending_mode().size();
        ScreenBounds::builder()
            .origin(origin)
            .size((i32::from(width), i32::from(height)).into())
            .scale(self.scale)
            .build()
    }

    fn render(
        &mut self,
        graphics: &mut DrmGraphics,
        state: Option<&HeadlessState>,
    ) -> Result<(bool, RenderElementStates), CompositorError> {
        let mut renderer = graphics.renderer()?;
        let scene = state.map(|state| (state, self.screen_bounds(state)));
        let elements: Vec<_> = scene
            .into_iter()
            .flat_map(|(state, bounds)| screen_list(&mut renderer, &state.scene(), bounds))
            .collect();
        let flags = scene.map_or(FrameFlags::DEFAULT, |(state, bounds)| {
            scanout_flags(&state.windows, bounds, &mut self.scanout)
        });
        let RenderFrameResult {
            is_empty, states, ..
        } = self
            .compositor
            .render_frame(&mut renderer, &elements, self.background, flags)
            .map_err(reported)?;
        Ok((is_empty, states))
    }
}

fn reported<Failure: Debug>(failure: Failure) -> CompositorError {
    warn!(?failure, "DRM frame failed");
    CompositorError::Unavailable
}
