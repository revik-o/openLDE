use std::sync::mpsc::Sender;
use std::time::Duration;

use bon::Builder;
use openlde_window_management::OutputIdentifier;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::renderer::Color32F;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use tracing::warn;

use crate::CompositorError;
use crate::backend_loop::MessageHandler;
use crate::compositor_state::HeadlessState;
use crate::drm_connectors::{ConnectedConnector, connected_connectors};
use crate::drm_graphics::DrmGraphics;
use crate::drm_message::DrmMessage;
use crate::drm_screen::{DrmScreen, FollowUp};
use crate::frame_retry::{RETRY_INTERVAL, schedule_after};

const ESTIMATED_FRAME_INTERVAL: Duration = Duration::from_millis(16);

pub(crate) type FrameScheduling = (LoopHandle<'static, HeadlessState>, Sender<DrmMessage>);
type ScreenAction = fn(&mut DrmScreen) -> Result<FollowUp, CompositorError>;

#[derive(Builder)]
pub(crate) struct DrmDisplay {
    screens: Vec<DrmScreen>,
    graphics: DrmGraphics,
    scheduling: FrameScheduling,
    background: Color32F,
    #[builder(default)]
    paused: bool,
}

impl DrmDisplay {
    pub(crate) fn light(
        graphics: DrmGraphics,
        state: &mut HeadlessState,
        (scheduling, background): (FrameScheduling, Color32F),
    ) -> Result<Self, CompositorError> {
        let mut display = Self::builder()
            .screens(Vec::new())
            .graphics(graphics)
            .scheduling(scheduling)
            .background(background)
            .build();
        display.light_screens(state)?;
        Ok(display)
    }

    pub(crate) fn redraw_all(&mut self, state: &HeadlessState) -> Result<(), CompositorError> {
        self.crtcs()
            .into_iter()
            .try_for_each(|crtc| self.redraw(crtc, state))
    }

    fn redraw(&mut self, crtc: CrtcHandle, state: &HeadlessState) -> Result<(), CompositorError> {
        if self.paused || !self.graphics.is_active() {
            return Ok(());
        }
        let Some(screen) = self.screens.iter_mut().find(|screen| screen.crtc() == crtc) else {
            return Ok(());
        };
        let follow_up = screen.request_redraw(&mut self.graphics, state)?;
        self.follow_up((crtc, follow_up), state)
    }

    fn follow_up(
        &mut self,
        (crtc, follow_up): (CrtcHandle, FollowUp),
        state: &HeadlessState,
    ) -> Result<(), CompositorError> {
        match follow_up {
            FollowUp::Idle => Ok(()),
            FollowUp::Redraw => self.redraw(crtc, state),
            FollowUp::EstimateFrame => {
                self.schedule(ESTIMATED_FRAME_INTERVAL, DrmMessage::FrameDue(crtc))
            }
            FollowUp::Retry => self.schedule(RETRY_INTERVAL, DrmMessage::RetryDue(crtc)),
        }
    }

    fn frame_shown(
        &mut self,
        crtc: CrtcHandle,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        let follow_up = match self.screen(crtc) {
            Some(screen) => screen.frame_shown(state)?,
            None => FollowUp::Idle,
        };
        self.follow_up((crtc, follow_up), state)
    }

    fn act_on(
        &mut self,
        (crtc, action): (CrtcHandle, ScreenAction),
        state: &HeadlessState,
    ) -> Result<(), CompositorError> {
        let follow_up = self.screen(crtc).map_or(Ok(FollowUp::Idle), action)?;
        self.follow_up((crtc, follow_up), state)
    }

    fn resume(&mut self, state: &mut HeadlessState) -> Result<(), CompositorError> {
        let was_paused = self.paused;
        if was_paused || self.screens.is_empty() {
            self.graphics.activate()?;
            self.paused = false;
        }
        if was_paused {
            self.crtcs()
                .into_iter()
                .try_for_each(|crtc| self.act_on((crtc, DrmScreen::reset), state))?;
        }
        self.light_screens(state)?;
        self.redraw_all(state)
    }

    fn light_screens(&mut self, state: &mut HeadlessState) -> Result<(), CompositorError> {
        if !self.screens.is_empty() || !self.graphics.is_active() {
            return Ok(());
        }
        connected_connectors(self.graphics.device())?
            .into_iter()
            .zip(0_u64..)
            .try_for_each(|(connected, index)| {
                self.light_screen((&connected, OutputIdentifier::new(index)), state)
            })?;
        if self.screens.is_empty() {
            return Err(CompositorError::Unavailable);
        }
        state.centre_pointer();
        Ok(())
    }

    fn light_screen(
        &mut self,
        (connected, identifier): (&ConnectedConnector, OutputIdentifier),
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        let Some(crtc) = connected.free_crtc(&self.crtcs()) else {
            return Ok(());
        };
        let looks = (crtc, identifier, self.background);
        match DrmScreen::light(&mut self.graphics, connected, looks) {
            Ok((screen, record)) => {
                state.connect_output(record)?;
                self.screens.push(screen);
            }
            Err(error) => {
                warn!(connector = %connected.name(), ?error, "DRM screen stays dark");
            }
        }
        Ok(())
    }

    fn crtcs(&self) -> Vec<CrtcHandle> {
        self.screens.iter().map(DrmScreen::crtc).collect()
    }

    fn screen(&mut self, crtc: CrtcHandle) -> Option<&mut DrmScreen> {
        self.screens.iter_mut().find(|screen| screen.crtc() == crtc)
    }

    fn schedule(&self, delay: Duration, message: DrmMessage) -> Result<(), CompositorError> {
        let (loop_handle, messages) = &self.scheduling;
        let messages = messages.clone();
        schedule_after(loop_handle, delay, move |_state| {
            let _ = messages.send(message);
        })
    }
}

impl MessageHandler for DrmDisplay {
    type Message = DrmMessage;

    const CONTENT_CHANGED: DrmMessage = DrmMessage::ContentChanged;

    fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        self.graphics.import_dmabuf(dmabuf)
    }

    fn handle(
        &mut self,
        message: DrmMessage,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        match message {
            DrmMessage::ContentChanged => self.redraw_all(state),
            DrmMessage::FrameShown(crtc) => self.frame_shown(crtc, state),
            DrmMessage::FrameDue(crtc) => {
                self.screen(crtc)
                    .into_iter()
                    .for_each(|screen| screen.frame_due(state));
                Ok(())
            }
            DrmMessage::RetryDue(crtc) => self.act_on((crtc, DrmScreen::retry_due), state),
            DrmMessage::SessionPaused => {
                self.paused = true;
                self.graphics.pause();
                Ok(())
            }
            DrmMessage::SessionActivated => self.resume(state),
        }
    }
}
