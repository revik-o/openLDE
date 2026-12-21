use std::sync::mpsc::Sender;
use std::time::Duration;

use bon::Builder;
use openlde_window_management::OutputIdentifier;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::renderer::Color32F;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use tracing::{info, warn};

use crate::backend_loop::MessageHandler;
use crate::compositor_state::HeadlessState;
use crate::drm_connectors::{ConnectedConnector, connected_connectors};
use crate::drm_graphics::DrmGraphics;
use crate::drm_message::DrmMessage;
use crate::drm_screen::{DrmScreen, FollowUp};
use crate::frame_retry::{RETRY_INTERVAL, schedule_after};
use crate::presentation_timing::PresentationTiming;
use crate::stale_flips::StaleFlips;
use crate::{CompositorError, connector_changes};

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
    #[builder(default)]
    next_identifier: u64,
    #[builder(default)]
    stale_flips: StaleFlips,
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
        display.follow_connectors(state)?;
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
        (crtc, timing): (CrtcHandle, PresentationTiming),
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        if self.stale_flips.absorb(crtc) {
            return self.follow_connectors(state);
        }
        let follow_up = match self.screen(crtc) {
            Some(screen) => screen.frame_shown(state, timing)?,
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
        let appeared = self.darken_unplugged(state)?;
        if was_paused {
            self.crtcs()
                .into_iter()
                .try_for_each(|crtc| self.act_on((crtc, DrmScreen::reset), state))?;
        }
        appeared.map_or(Ok(()), |appeared| self.light_appeared(&appeared, state))
    }

    fn follow_connectors(&mut self, state: &mut HeadlessState) -> Result<(), CompositorError> {
        let appeared = self.darken_unplugged(state)?;
        appeared.map_or(Ok(()), |appeared| self.light_appeared(&appeared, state))
    }

    fn darken_unplugged(
        &mut self,
        state: &mut HeadlessState,
    ) -> Result<Option<Vec<ConnectedConnector>>, CompositorError> {
        if self.paused || !self.graphics.is_active() {
            return Ok(None);
        }
        let connected = connected_connectors(self.graphics.device())?;
        let identities: Vec<String> = connected.iter().map(ConnectedConnector::identity).collect();
        let changes = connector_changes(&self.lit_identities(), &identities);
        changes
            .disappeared
            .iter()
            .try_for_each(|identity| self.darken_screen(identity, state))?;
        let appeared = connected
            .into_iter()
            .filter(|connector| changes.appeared.contains(&connector.identity()))
            .collect();
        Ok(Some(appeared))
    }

    fn light_appeared(
        &mut self,
        appeared: &[ConnectedConnector],
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        let starting = self.next_identifier == 0;
        let was_dark = self.screens.is_empty();
        appeared
            .iter()
            .try_for_each(|connector| self.light_screen(connector, state))?;
        if starting && self.screens.is_empty() {
            return Err(CompositorError::Unavailable);
        }
        if was_dark {
            state.centre_pointer();
        }
        self.redraw_all(state)
    }

    fn light_screen(
        &mut self,
        connected: &ConnectedConnector,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        let free_crtc = connected.free_crtc(&self.crtcs());
        if free_crtc.is_some_and(|crtc| self.stale_flips.is_awaited(crtc)) {
            return Ok(());
        }
        log_change(&connected.identity(), "appeared");
        let Some(crtc) = free_crtc else {
            return Ok(());
        };
        let identifier = OutputIdentifier::new(self.next_identifier);
        self.next_identifier += 1;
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

    fn darken_screen(
        &mut self,
        identity: &str,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        log_change(identity, "disappeared");
        let position = self
            .screens
            .iter()
            .position(|screen| screen.connector_identity() == identity);
        match position {
            Some(position) => {
                let screen = self.screens.remove(position);
                self.stale_flips
                    .screen_dropped(screen.crtc(), screen.flip_pending());
                state.disconnect_output(screen.identifier())
            }
            None => Ok(()),
        }
    }

    fn lit_identities(&self) -> Vec<String> {
        self.screens
            .iter()
            .map(|screen| screen.connector_identity().to_owned())
            .collect()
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

fn log_change(identity: &str, change: &str) {
    info!(connector = %identity, "DRM connector {change}");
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
        let handled = match message {
            DrmMessage::ContentChanged => self.redraw_all(state),
            DrmMessage::FrameShown(crtc, timing) => self.frame_shown((crtc, timing), state),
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
            DrmMessage::ConnectorsChanged => self.follow_connectors(state),
        };
        state.schedule_timers(&self.scheduling.0);
        handled
    }
}
