use bon::Builder;
use openlde_window_management::WindowIdentifier;
use smithay::backend::input::{ButtonState, InputTime};
use smithay::input::pointer::{
    AxisFrame, ButtonEvent, Focus as PointerFocusChange, GestureHoldBeginEvent,
    GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent,
    GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent, GrabStartData,
    MotionEvent, PointerGrab, PointerInnerHandle, RelativeMotionEvent,
};
use smithay::utils::{SERIAL_COUNTER, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;
use crate::held_pointer::HeldPointer;
use crate::pointer_handling::Focus;

type Handle<'handle> = PointerInnerHandle<'handle, HeadlessState>;

macro_rules! forward_gestures {
    ($($gesture:ident: $event:ty),* $(,)?) => {
        $(
            fn $gesture(&mut self, state: &mut HeadlessState, handle: &mut Handle<'_>, event: &$event) {
                handle.$gesture(state, event);
            }
        )*
    };
}

#[derive(Builder)]
pub(crate) struct HeldGrab<Held> {
    start_data: GrabStartData<HeadlessState>,
    held: Held,
}

impl<Held: HeldPointer> HeldGrab<Held> {
    fn report_moved_focus(
        &self,
        state: &mut HeadlessState,
        (handle, time): (&mut Handle<'_>, InputTime),
    ) {
        let focus = self.held.focus(state, &self.start_data);
        if focus != handle.current_focus() {
            let event = MotionEvent {
                location: handle.current_location(),
                serial: SERIAL_COUNTER.next_serial(),
                time,
            };
            handle.motion(state, focus, &event);
        }
    }
}

impl<Held: HeldPointer> PointerGrab<HeadlessState> for HeldGrab<Held> {
    fn motion(
        &mut self,
        state: &mut HeadlessState,
        handle: &mut Handle<'_>,
        _focus: Option<Focus>,
        event: &MotionEvent,
    ) {
        let focus = self.held.focus(state, &self.start_data);
        handle.motion(state, focus, event);
        self.held
            .follow(state, event.location - self.start_data.location);
    }

    fn relative_motion(
        &mut self,
        state: &mut HeadlessState,
        handle: &mut Handle<'_>,
        _focus: Option<Focus>,
        event: &RelativeMotionEvent,
    ) {
        let focus = self.held.focus(state, &self.start_data);
        handle.relative_motion(state, focus, event);
    }

    fn button(&mut self, state: &mut HeadlessState, handle: &mut Handle<'_>, event: &ButtonEvent) {
        self.report_moved_focus(state, (handle, event.time));
        handle.button(state, event);
        let released = event.state == ButtonState::Released;
        let starter_released = self.held.ends_with_starting_button()
            && event.button == self.start_data.button
            && released;
        if starter_released || (released && handle.current_pressed().is_empty()) {
            handle.unset_grab(self, state, event.serial, event.time, false);
        }
    }

    fn axis(&mut self, state: &mut HeadlessState, handle: &mut Handle<'_>, details: AxisFrame) {
        self.report_moved_focus(state, (handle, details.time));
        handle.axis(state, details);
    }

    fn frame(&mut self, state: &mut HeadlessState, handle: &mut Handle<'_>) {
        handle.frame(state);
    }

    forward_gestures! {
        gesture_swipe_begin: GestureSwipeBeginEvent,
        gesture_swipe_update: GestureSwipeUpdateEvent,
        gesture_swipe_end: GestureSwipeEndEvent,
        gesture_pinch_begin: GesturePinchBeginEvent,
        gesture_pinch_update: GesturePinchUpdateEvent,
        gesture_pinch_end: GesturePinchEndEvent,
        gesture_hold_begin: GestureHoldBeginEvent,
        gesture_hold_end: GestureHoldEndEvent,
    }

    fn start_data(&self) -> &GrabStartData<HeadlessState> {
        &self.start_data
    }

    fn unset(&mut self, state: &mut HeadlessState) {
        self.held.finish(state);
    }
}

impl HeadlessState {
    pub(crate) fn hold_pointer(
        &mut self,
        held: impl HeldPointer,
        (start_data, serial): (GrabStartData<Self>, Serial),
    ) {
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        let grab = HeldGrab::builder()
            .start_data(start_data)
            .held(held)
            .build();
        pointer.set_grab(self, grab, serial, PointerFocusChange::Clear);
    }

    pub(crate) fn press_on_window(
        &self,
        toplevel: &ToplevelSurface,
        serial: Serial,
    ) -> Option<(WindowIdentifier, GrabStartData<Self>)> {
        let pointer = self.seat.get_pointer()?;
        let window = self.windows.identifier_of(toplevel.wl_surface())?;
        let start_data = pointer.grab_start_data().filter(|start_data| {
            pointer.has_grab(serial)
                && self.pressed_buttons.get(&start_data.button) == Some(&serial)
        })?;
        let (pressed, _) = start_data.focus.as_ref()?;
        (self.windows.identifier_of_tree(pressed) == Some(window)).then_some((window, start_data))
    }
}
