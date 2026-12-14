use bon::Builder;
use smithay::backend::input::InputTime;
use smithay::input::pointer::{
    AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent,
    GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent,
    GestureSwipeUpdateEvent, GrabStartData, MotionEvent, PointerGrab, PointerInnerHandle,
    RelativeMotionEvent,
};
use smithay::utils::SERIAL_COUNTER;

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
        if handle.current_pressed().is_empty() {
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
