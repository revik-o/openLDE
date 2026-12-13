use std::sync::mpsc::Sender;
use std::time::Duration;

use bon::Builder;
use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::renderer::Color32F;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use tracing::warn;

use crate::CompositorError;
use crate::backend_loop::MessageHandler;
use crate::compositor_state::HeadlessState;
use crate::drm_connectors::connected_connectors;
use crate::drm_graphics::{DrmGraphics, unavailable};
use crate::drm_message::DrmMessage;
use crate::drm_screen::{Drawn, DrmScreen};

const ESTIMATED_FRAME_INTERVAL: Duration = Duration::from_millis(16);

pub(crate) type FrameScheduling = (LoopHandle<'static, HeadlessState>, Sender<DrmMessage>);
type LitScreen = (DrmScreen, OutputRecord);

#[derive(Builder)]
pub(crate) struct DrmDisplay {
    screens: Vec<DrmScreen>,
    graphics: DrmGraphics,
    scheduling: FrameScheduling,
    #[builder(default)]
    paused: bool,
}

impl DrmDisplay {
    pub(crate) fn light(
        mut graphics: DrmGraphics,
        state: &mut HeadlessState,
        (scheduling, background): (FrameScheduling, Color32F),
    ) -> Result<Self, CompositorError> {
        let screens = lit_screens(&mut graphics, background)?
            .into_iter()
            .map(|(screen, record)| state.connect_output(record).map(|()| screen))
            .collect::<Result<Vec<_>, CompositorError>>()?;
        if screens.is_empty() {
            return Err(CompositorError::Unavailable);
        }
        state.centre_pointer();
        Ok(Self::builder()
            .screens(screens)
            .graphics(graphics)
            .scheduling(scheduling)
            .build())
    }

    pub(crate) fn redraw_all(&mut self, state: &HeadlessState) -> Result<(), CompositorError> {
        if self.paused || !self.graphics.is_active() {
            return Ok(());
        }
        let crtcs: Vec<CrtcHandle> = self.screens.iter().map(DrmScreen::crtc).collect();
        crtcs
            .into_iter()
            .try_for_each(|crtc| self.redraw(crtc, state))
    }

    fn redraw(&mut self, crtc: CrtcHandle, state: &HeadlessState) -> Result<(), CompositorError> {
        let Some(screen) = self.screens.iter_mut().find(|screen| screen.crtc() == crtc) else {
            return Ok(());
        };
        if screen.request_redraw(&mut self.graphics, state)? == Some(Drawn::Unchanged) {
            self.schedule_frame(crtc)?;
        }
        Ok(())
    }

    fn frame_shown(
        &mut self,
        crtc: CrtcHandle,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        let wanted = match self.screen(crtc) {
            Some(screen) => screen.frame_shown(state)?,
            None => false,
        };
        if wanted && !self.paused {
            self.redraw(crtc, state)?;
        }
        Ok(())
    }

    fn resume(&mut self, state: &HeadlessState) -> Result<(), CompositorError> {
        if self.paused {
            self.graphics.activate()?;
            self.screens.iter_mut().try_for_each(DrmScreen::reset)?;
            self.paused = false;
        }
        self.redraw_all(state)
    }

    fn screen(&mut self, crtc: CrtcHandle) -> Option<&mut DrmScreen> {
        self.screens.iter_mut().find(|screen| screen.crtc() == crtc)
    }

    fn schedule_frame(&self, crtc: CrtcHandle) -> Result<(), CompositorError> {
        let (loop_handle, messages) = &self.scheduling;
        let messages = messages.clone();
        loop_handle
            .insert_source(
                Timer::from_duration(ESTIMATED_FRAME_INTERVAL),
                move |_, (), _state| {
                    let _ = messages.send(DrmMessage::FrameDue(crtc));
                    TimeoutAction::Drop
                },
            )
            .map(drop)
            .map_err(unavailable)
    }
}

fn lit_screens(
    graphics: &mut DrmGraphics,
    background: Color32F,
) -> Result<Vec<LitScreen>, CompositorError> {
    Ok(connected_connectors(graphics.device())?
        .into_iter()
        .zip(0_u64..)
        .fold(Vec::new(), |mut lit, (connected, index)| {
            let taken: Vec<CrtcHandle> = lit.iter().map(|(screen, _)| screen.crtc()).collect();
            let screen = connected.free_crtc(&taken).and_then(|crtc| {
                let identifier = OutputIdentifier::new(index);
                DrmScreen::light(graphics, &connected, (crtc, identifier, background))
                    .inspect_err(|error| {
                        warn!(connector = %connected.name(), ?error, "DRM screen stays dark");
                    })
                    .ok()
            });
            lit.extend(screen);
            lit
        }))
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
            DrmMessage::SessionPaused => {
                self.paused = true;
                self.graphics.pause();
                Ok(())
            }
            DrmMessage::SessionActivated => self.resume(state),
        }
    }
}
