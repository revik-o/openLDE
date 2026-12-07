use bon::Builder;
use openlde_window_management::WindowIdentifier;
use smithay::input::pointer::{
    AxisFrame, ButtonEvent, Focus, GestureHoldBeginEvent, GestureHoldEndEvent,
    GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent,
    GestureSwipeEndEvent, GestureSwipeUpdateEvent, GrabStartData, MotionEvent, PointerGrab,
    PointerInnerHandle, RelativeMotionEvent,
};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Point, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;

type Handle<'handle> = PointerInnerHandle<'handle, HeadlessState>;
type Hovered = Option<(WlSurface, Point<f64, Logical>)>;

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
pub(crate) struct MoveGrab {
    start_data: GrabStartData<HeadlessState>,
    window: WindowIdentifier,
    initial_origin: Point<f64, Logical>,
}

impl PointerGrab<HeadlessState> for MoveGrab {
    fn motion(
        &mut self,
        state: &mut HeadlessState,
        handle: &mut Handle<'_>,
        _focus: Hovered,
        event: &MotionEvent,
    ) {
        handle.motion(state, None, event);
        let origin =
            (self.initial_origin + event.location - self.start_data.location).to_i32_round::<i32>();
        state.move_window((self.window, origin.x, origin.y));
    }

    fn relative_motion(
        &mut self,
        state: &mut HeadlessState,
        handle: &mut Handle<'_>,
        _focus: Hovered,
        event: &RelativeMotionEvent,
    ) {
        handle.relative_motion(state, None, event);
    }

    fn button(&mut self, state: &mut HeadlessState, handle: &mut Handle<'_>, event: &ButtonEvent) {
        handle.button(state, event);
        if handle.current_pressed().is_empty() {
            handle.unset_grab(self, state, event.serial, event.time, true);
        }
    }

    fn axis(&mut self, state: &mut HeadlessState, handle: &mut Handle<'_>, details: AxisFrame) {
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

    fn unset(&mut self, _state: &mut HeadlessState) {}
}

impl HeadlessState {
    pub(crate) fn start_move(
        &mut self,
        (window, start_data): (WindowIdentifier, GrabStartData<Self>),
        serial: Serial,
    ) {
        let (Some(pointer), Some(frame)) = (self.seat.get_pointer(), self.windows.frame(window))
        else {
            return;
        };
        let grab = MoveGrab::builder()
            .start_data(start_data)
            .window(window)
            .initial_origin(Point::from((f64::from(frame.x), f64::from(frame.y))))
            .build();
        pointer.set_grab(self, grab, serial, Focus::Clear);
    }

    pub(crate) fn move_on_request(&mut self, toplevel: &ToplevelSurface, serial: Serial) {
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        let window = self.windows.identifier_of(toplevel.wl_surface());
        let start_data = pointer
            .grab_start_data()
            .filter(|_| pointer.has_grab(serial));
        let pressed_window = start_data
            .as_ref()
            .and_then(|start_data| start_data.focus.as_ref())
            .and_then(|(surface, _)| self.windows.identifier_of_tree(surface));
        if let (Some(window), Some(start_data)) =
            (window.filter(|_| pressed_window == window), start_data)
        {
            self.start_move((window, start_data), serial);
        }
    }

    fn move_window(&mut self, moved: (WindowIdentifier, i32, i32)) {
        if let Some(area) = self.outputs.bounds() {
            self.windows.move_frame(moved, area);
        }
    }
}
