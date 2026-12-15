use openlde_window_management::{Size, WindowIdentifier};
use smithay::input::pointer::GrabStartData;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge;
use smithay::utils::{Logical, Point, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;
use crate::held_pointer::HeldPointer;
use crate::resize_edges::ResizeEdges;

pub(crate) type ResizeTarget = (WindowIdentifier, ResizeEdges);

#[derive(Clone, Copy)]
pub(crate) struct WindowResize {
    target: ResizeTarget,
    initial_size: Size,
}

impl HeldPointer for WindowResize {
    fn follow(&self, state: &mut HeadlessState, travelled: Point<f64, Logical>) {
        let Some(bounds) = state.outputs.bounds() else {
            return;
        };
        let (_, edges) = self.target;
        let travelled = travelled.to_i32_round::<i32>();
        let initial = self.initial_size;
        let wanted = Size::new(
            initial
                .width
                .saturating_add(travelled.x.saturating_mul(edges.horizontal)),
            initial
                .height
                .saturating_add(travelled.y.saturating_mul(edges.vertical)),
        );
        state.windows.request_size(self.target, (wanted, bounds));
    }

    fn finish(&self, state: &mut HeadlessState) {
        let (window, _) = self.target;
        state.windows.finish_resize(window);
    }
}

impl HeadlessState {
    pub(crate) fn start_resize(
        &mut self,
        (target, start_data): (ResizeTarget, GrabStartData<Self>),
        serial: Serial,
    ) {
        let (window, edges) = target;
        let Some(initial_size) = self.windows.begin_resize(window, serial) else {
            return;
        };
        let resizing = WindowResize {
            target,
            initial_size,
        };
        let pressed_at = start_data.location;
        self.hold_pointer(resizing, (start_data, serial));
        self.cursor.show_resize(Some(edges.cursor()));
        if let Some(location) = self.pointer_location {
            resizing.follow(self, location - pressed_at);
        }
    }

    pub(crate) fn resize_on_request(
        &mut self,
        toplevel: &ToplevelSurface,
        (serial, edge): (Serial, ResizeEdge),
    ) {
        let edges = ResizeEdges::from_bits(u32::from(edge));
        if let (Some(edges), Some((window, start_data))) =
            (edges, self.press_on_window(toplevel, serial))
        {
            self.start_resize(((window, edges), start_data), serial);
        }
    }
}
