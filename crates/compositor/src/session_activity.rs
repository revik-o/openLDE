use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::input_action::InputAction;

impl HeadlessState {
    pub(crate) fn pause_session(&mut self) -> Result<(), CompositorError> {
        self.session_paused = true;
        self.apply_input(InputAction::ReleaseHeld)
            .map(|_shortcut| ())
    }

    pub(crate) fn activate_session(&mut self) -> Result<(), CompositorError> {
        self.session_paused = false;
        self.display
            .flush_clients()
            .map_err(|_| CompositorError::Unavailable)
    }
}
