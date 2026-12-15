use openlde_window_management::WindowIdentifier;
use smithay::input::pointer::GrabStartData;
use smithay::utils::{Logical, Point, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;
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
        let Some(frame) = self.windows.frame(window) else {
            return;
        };
        let moving = WindowMove {
            window,
            initial_origin: Point::from((f64::from(frame.x), f64::from(frame.y))),
        };
        self.hold_pointer(moving, (start_data, serial));
        self.dragged_window = Some(window);
    }

    pub(crate) fn move_on_request(&mut self, toplevel: &ToplevelSurface, serial: Serial) {
        if let Some(pressed) = self.press_on_window(toplevel, serial) {
            self.start_move(pressed, serial);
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
