use std::sync::{Mutex, MutexGuard, PoisonError};

use wayland_protocols::wp::presentation_time::client::wp_presentation_feedback::Event;

use crate::presentation_feedback::PresentationFeedback;

#[derive(Debug, Default)]
pub(crate) struct PresentationLog {
    outcome: Mutex<Option<PresentationFeedback>>,
}

impl PresentationLog {
    pub(crate) fn outcome(&self) -> Option<PresentationFeedback> {
        *self.lock()
    }

    pub(crate) fn apply(&self, event: &Event) {
        match *event {
            Event::Presented { refresh, .. } => {
                *self.lock() = Some(PresentationFeedback::Presented {
                    refresh_nanoseconds: refresh,
                });
            }
            Event::Discarded => *self.lock() = Some(PresentationFeedback::Discarded),
            _ => {}
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<PresentationFeedback>> {
        self.outcome.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
