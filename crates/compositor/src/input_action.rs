use smithay::backend::input::{
    Event, InputBackend, InputEvent, InputTime, KeyState, KeyboardKeyEvent,
};
use smithay::input::keyboard::{FilterResult, KeyboardHandle, Keycode};
use smithay::utils::SERIAL_COUNTER;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;

const EVDEV_OFFSET: u32 = 8;

#[derive(Clone, Copy)]
pub(crate) enum InputAction {
    Key(Keycode, KeyState, InputTime),
    ReleaseKeys,
}

impl InputAction {
    pub(crate) fn evdev_key(keycode: u32, state: KeyState) -> Self {
        let keycode = Keycode::new(keycode.saturating_add(EVDEV_OFFSET));
        Self::Key(keycode, state, InputTime::now())
    }

    pub(crate) fn from_backend<Backend: InputBackend>(event: &InputEvent<Backend>) -> Option<Self> {
        match event {
            InputEvent::Keyboard { event } => {
                Some(Self::Key(event.key_code(), event.state(), event.time()))
            }
            _ => None,
        }
    }
}

impl HeadlessState {
    pub(crate) fn apply_input(&mut self, action: InputAction) -> Result<(), CompositorError> {
        let keyboard = self
            .seat
            .get_keyboard()
            .ok_or(CompositorError::Unavailable)?;
        match action {
            InputAction::Key(keycode, state, time) => {
                self.send_key(&keyboard, (keycode, state, time));
            }
            InputAction::ReleaseKeys => keyboard.pressed_keys().into_iter().for_each(|keycode| {
                self.send_key(&keyboard, (keycode, KeyState::Released, InputTime::now()));
            }),
        }
        self.display
            .flush_clients()
            .map_err(|_| CompositorError::Unavailable)
    }

    fn send_key(
        &mut self,
        keyboard: &KeyboardHandle<Self>,
        (keycode, state, time): (Keycode, KeyState, InputTime),
    ) {
        let serial = SERIAL_COUNTER.next_serial();
        keyboard.input::<(), _>(self, keycode, state, serial, time, |_, _, _| {
            FilterResult::Forward
        });
    }
}
