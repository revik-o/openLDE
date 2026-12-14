use openlde_window_management::WindowIdentifier;
use smithay::input::pointer::{Focus, GrabStartData};
use smithay::utils::{Logical, Point, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;
use crate::held_grab::HeldGrab;
use crate::held_pointer::HeldPointer;

pub(crate) struct WindowMove {
    window: WindowIdentifier,
    initial_origin: Point<f64, Logical>,
}

impl HeldPointer for WindowMove {
    fn follow(&self, state: &mut HeadlessState, travelled: Point<f64, Logical>) {
        let origin = (self.initial_origin + travelled).to_i32_round::<i32>();
        state.move_window((self.window, origin.x, origin.y));
    }

    fn finish(&self, state: &mut HeadlessState) {
        state.dragged_window = None;
    }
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
        let moving = WindowMove {
            window,
            initial_origin: Point::from((f64::from(frame.x), f64::from(frame.y))),
        };
        let grab = HeldGrab::builder()
            .start_data(start_data)
            .held(moving)
            .build();
        pointer.set_grab(self, grab, serial, Focus::Clear);
        self.dragged_window = Some(window);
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
        let Some(area) = self.outputs.bounds() else {
            return;
        };
        let (window, ..) = moved;
        let before = self.windows.frame(window);
        self.windows.move_frame(moved, area);
        if self.windows.frame(window) != before {
            self.windows.forget_return_place(window);
        }
    }
}
