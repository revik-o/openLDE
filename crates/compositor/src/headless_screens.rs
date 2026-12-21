use std::mem::take;

use bon::Builder;
use openlde_window_management::OutputIdentifier;
use smithay::reexports::calloop::{LoopHandle, LoopSignal};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::frame_retry::{FrameRetry, RETRY_INTERVAL, schedule_after};
use crate::offscreen_output::ScreenArea;
use crate::shown_states::ShownStates;

#[derive(Builder)]
struct HeadlessScreen {
    identifier: OutputIdentifier,
    #[builder(default)]
    retry: FrameRetry,
    #[builder(default)]
    failing_frames: u32,
}

impl HeadlessScreen {
    fn injected_failure(&mut self) -> Result<(), CompositorError> {
        let Some(left) = self.failing_frames.checked_sub(1) else {
            return Ok(());
        };
        self.failing_frames = left;
        Err(CompositorError::Unavailable)
    }
}

#[derive(Default, Builder)]
pub(crate) struct HeadlessScreens {
    #[builder(skip)]
    screens: Vec<HeadlessScreen>,
    #[builder(skip)]
    unscheduled_retries: Vec<OutputIdentifier>,
    #[builder(default)]
    pub(crate) shown: ShownStates,
}

impl HeadlessScreens {
    fn screen(&mut self, identifier: OutputIdentifier) -> Option<&mut HeadlessScreen> {
        if !self
            .screens
            .iter()
            .any(|screen| screen.identifier == identifier)
        {
            let added = HeadlessScreen::builder().identifier(identifier).build();
            self.screens.push(added);
        }
        self.screens
            .iter_mut()
            .find(|screen| screen.identifier == identifier)
    }

    pub(crate) fn forget(&mut self, identifier: OutputIdentifier) {
        self.screens
            .retain(|screen| screen.identifier != identifier);
        self.shown.forget(identifier);
    }
}

impl HeadlessState {
    pub(crate) fn present_output(
        &mut self,
        identifier: OutputIdentifier,
    ) -> Result<(), CompositorError> {
        if self.headless_screen(identifier)?.retry.is_pending() {
            return Ok(());
        }
        self.draw_output(identifier)
    }

    pub(crate) fn fail_frames(
        &mut self,
        identifier: OutputIdentifier,
        count: u32,
    ) -> Result<(), CompositorError> {
        self.headless_screen(identifier)?.failing_frames = count;
        Ok(())
    }

    pub(crate) fn schedule_retries(&mut self, loop_handle: &LoopHandle<'static, Self>) {
        let scheduled = take(&mut self.headless_screens.unscheduled_retries)
            .into_iter()
            .try_for_each(|identifier| {
                schedule_after(loop_handle, RETRY_INTERVAL, move |state| {
                    state.retry_output(identifier);
                })
            });
        self.stop_on_failure(scheduled);
    }

    fn retry_output(&mut self, identifier: OutputIdentifier) {
        let screen = self.headless_screen(identifier);
        if screen.is_ok_and(|screen| screen.retry.take_pending()) {
            let drawn = self.draw_output(identifier);
            self.stop_on_failure(drawn);
        }
    }

    fn draw_output(&mut self, identifier: OutputIdentifier) -> Result<(), CompositorError> {
        let area = self
            .screen_area(identifier)
            .ok_or(CompositorError::Unavailable)?;
        let drawn = self
            .headless_screen(identifier)?
            .injected_failure()
            .and_then(|()| self.offscreen.screen_states(&self.scene(), area));
        let retry = &mut self.headless_screen(identifier)?.retry;
        match drawn {
            Ok(states) => {
                retry.succeeded();
                self.send_frame_feedback(&states, identifier);
            }
            Err(error) => {
                retry.failed(error)?;
                self.headless_screens.unscheduled_retries.push(identifier);
            }
        }
        Ok(())
    }

    fn headless_screen(
        &mut self,
        identifier: OutputIdentifier,
    ) -> Result<&mut HeadlessScreen, CompositorError> {
        self.outputs
            .output_of(identifier)
            .and_then(|_| self.headless_screens.screen(identifier))
            .ok_or(CompositorError::Unavailable)
    }

    pub(crate) fn screen_area(&self, identifier: OutputIdentifier) -> Option<ScreenArea> {
        let output = self.outputs.output_of(identifier)?;
        let origin = self.outputs.logical_origin(identifier)?;
        let size = output.current_mode()?.size;
        Some((origin, size, output.current_scale().fractional_scale()))
    }

    pub(crate) fn stop_on_failure(&mut self, outcome: Result<(), CompositorError>) {
        if let Err(error) = outcome {
            self.failure = Some(error);
            self.loop_signal.iter().for_each(LoopSignal::stop);
        }
    }
}
