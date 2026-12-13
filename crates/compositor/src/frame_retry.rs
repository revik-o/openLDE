use std::mem::take;
use std::time::Duration;

use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};

use crate::compositor_state::HeadlessState;
use crate::{CompositorError, FrameFailures};

pub(crate) const RETRY_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Default)]
pub(crate) struct FrameRetry {
    failures: FrameFailures,
    pending: bool,
}

impl FrameRetry {
    pub(crate) fn failed(&mut self, error: CompositorError) -> Result<(), CompositorError> {
        if !self.failures.failed() {
            return Err(error);
        }
        self.pending = true;
        Ok(())
    }

    pub(crate) fn succeeded(&mut self) {
        self.failures.succeeded();
    }

    pub(crate) fn is_pending(&self) -> bool {
        self.pending
    }

    pub(crate) fn take_pending(&mut self) -> bool {
        take(&mut self.pending)
    }
}

pub(crate) fn schedule_after<Action>(
    loop_handle: &LoopHandle<'static, HeadlessState>,
    delay: Duration,
    action: Action,
) -> Result<(), CompositorError>
where
    Action: Fn(&mut HeadlessState) + 'static,
{
    loop_handle
        .insert_source(Timer::from_duration(delay), move |_, (), state| {
            action(state);
            TimeoutAction::Drop
        })
        .map(drop)
        .map_err(|_| CompositorError::Unavailable)
}
