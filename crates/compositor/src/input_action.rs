use std::time::Duration;

use openlde_input::SessionShortcut;
use smithay::backend::input::{
    AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent,
    InputTime, KeyState, KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent,
};
use smithay::input::keyboard::{KeyboardHandle, Keycode};
use smithay::input::pointer::AxisFrame;
use smithay::reexports::wayland_server::Resource;
use smithay::utils::{Logical, Point, SERIAL_COUNTER};
use tracing::warn;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::host_view::HostView;
use crate::rounded_length::rounded;
use crate::shortcut_actions::chord;

const EVDEV_OFFSET: u32 = 8;
const DISTANCE_PER_DETENT: f64 = 15.0;
const UNITS_PER_DETENT: f64 = 120.0;

#[derive(Clone, Copy)]
pub(crate) enum InputAction {
    Key(Keycode, KeyState, InputTime),
    PointerMotion(Point<f64, Logical>, InputTime),
    PointerMotionBy(Point<f64, Logical>, InputTime),
    PointerButton(u32, ButtonState, InputTime),
    PointerAxis(AxisFrame),
    ReleaseHeld,
}

impl InputAction {
    pub(crate) fn evdev_key(keycode: u32, state: KeyState) -> Self {
        let keycode = Keycode::new(keycode.saturating_add(EVDEV_OFFSET));
        Self::Key(keycode, state, InputTime::now())
    }

    pub(crate) fn motion_to(x: f64, y: f64) -> Self {
        Self::PointerMotion(Point::from((x, y)), InputTime::now())
    }

    pub(crate) fn motion_to_at(location: (f64, f64), time: Duration) -> Self {
        let microseconds = u64::try_from(time.as_micros()).unwrap_or(u64::MAX);
        Self::PointerMotion(Point::from(location), InputTime::from_micros(microseconds))
    }

    pub(crate) fn button(button: u32, state: ButtonState) -> Self {
        Self::PointerButton(button, state, InputTime::now())
    }

    pub(crate) fn scroll(horizontal: f64, vertical: f64) -> Self {
        let frame = AxisFrame::new(InputTime::now())
            .source(AxisSource::Continuous)
            .value(Axis::Horizontal, horizontal)
            .value(Axis::Vertical, vertical);
        Self::PointerAxis(frame)
    }

    pub(crate) fn from_backend<Backend: InputBackend>(
        event: &InputEvent<Backend>,
        view: HostView,
    ) -> Option<Self> {
        match event {
            InputEvent::Keyboard { event } => {
                Some(Self::Key(event.key_code(), event.state(), event.time()))
            }
            InputEvent::PointerMotionAbsolute { event } => {
                let host_pixel = Point::from((event.x(), event.y()));
                Some(Self::PointerMotion(
                    view.output_location(host_pixel),
                    event.time(),
                ))
            }
            InputEvent::PointerButton { event } => Some(Self::PointerButton(
                event.button_code(),
                event.state(),
                event.time(),
            )),
            InputEvent::PointerAxis { event } => {
                Some(Self::PointerAxis(axis_frame::<Backend>(event, view)))
            }
            _ => None,
        }
    }
}

fn axis_frame<Backend: InputBackend>(
    event: &Backend::PointerAxisEvent,
    view: HostView,
) -> AxisFrame {
    let source = event.source();
    [Axis::Horizontal, Axis::Vertical].into_iter().fold(
        AxisFrame::new(event.time()).source(source),
        |frame, axis| {
            let detents = event.amount_v120(axis);
            let distance = event.amount(axis).map_or_else(
                || detents.unwrap_or(0.0) * DISTANCE_PER_DETENT / UNITS_PER_DETENT,
                |host_pixels| host_pixels / view.scale,
            );
            if distance == 0.0 {
                let lifted = source == AxisSource::Finger && event.amount(axis).is_some();
                return if lifted { frame.stop(axis) } else { frame };
            }
            let frame = frame
                .relative_direction(axis, event.relative_direction(axis))
                .value(axis, distance);
            detents.map_or(frame, |units| frame.v120(axis, rounded(units)))
        },
    )
}

impl HeadlessState {
    pub(crate) fn apply_input(
        &mut self,
        action: InputAction,
    ) -> Result<Option<SessionShortcut>, CompositorError> {
        let keyboard = self
            .seat
            .get_keyboard()
            .ok_or(CompositorError::Unavailable)?;
        let shortcut = match action {
            InputAction::Key(keycode, state, time) => {
                self.send_key(&keyboard, (keycode, state, time))
            }
            InputAction::PointerMotion(location, time) => {
                self.follow_pointer_motion(time, |state| state.move_pointer(location, time));
                None
            }
            InputAction::PointerMotionBy(delta, time) => {
                self.follow_pointer_motion(time, |state| state.move_pointer_by(delta, time));
                None
            }
            InputAction::PointerButton(button, state, time) => {
                self.send_button((button, state), time);
                None
            }
            InputAction::PointerAxis(frame) => {
                self.send_axis(frame);
                None
            }
            InputAction::ReleaseHeld => {
                self.release_held(&keyboard);
                None
            }
        };
        if let Some(shortcut) = shortcut {
            self.act_on_shortcut(shortcut);
        }
        self.refresh_surface_outputs();
        self.flush_after_input();
        Ok(shortcut)
    }

    fn flush_after_input(&mut self) {
        if let Err(error) = self.display.flush_clients() {
            warn!(%error, "could not flush the clients after an input action");
        }
    }

    fn release_held(&mut self, keyboard: &KeyboardHandle<Self>) {
        keyboard.pressed_keys().into_iter().for_each(|keycode| {
            self.send_key(keyboard, (keycode, KeyState::Released, InputTime::now()));
        });
        self.release_buttons();
    }

    fn send_key(
        &mut self,
        keyboard: &KeyboardHandle<Self>,
        (keycode, state, time): (Keycode, KeyState, InputTime),
    ) -> Option<SessionShortcut> {
        let serial = SERIAL_COUNTER.next_serial();
        let intercepted = keyboard.input::<Option<SessionShortcut>, _>(
            self,
            keycode,
            state,
            serial,
            time,
            |compositor, modifiers, keysym| {
                let shortcut = chord(&keysym, *modifiers);
                compositor.intercept_shortcut((keycode, state), shortcut)
            },
        );
        if state == KeyState::Pressed && intercepted.is_none() {
            let recipient = keyboard
                .current_focus()
                .and_then(|surface| surface.client());
            self.recent_press
                .note_press((serial, None), recipient.map(|client| client.id()));
        }
        intercepted.flatten()
    }
}
