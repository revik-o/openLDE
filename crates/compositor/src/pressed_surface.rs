use std::iter::successors;

use smithay::input::pointer::{Focus as PointerFocusChange, GrabStartData};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Point, Serial};
use smithay::wayland::compositor::get_parent;

use crate::compositor_state::HeadlessState;
use crate::held_grab::HeldGrab;
use crate::held_pointer::HeldPointer;
use crate::pointer_handling::Focus;
use crate::surface_handlers::surface_offset;

pub(crate) struct PressedSurface {
    pressed_position: Point<f64, Logical>,
}

impl HeldPointer for PressedSurface {
    fn focus(
        &self,
        state: &HeadlessState,
        start_data: &GrabStartData<HeadlessState>,
    ) -> Option<Focus> {
        start_data.focus.clone().map(|(surface, origin)| {
            let moved = state
                .surface_position(&surface)
                .map_or_else(Point::default, |position| position - self.pressed_position);
            (surface, origin + moved)
        })
    }

    fn ends_with_starting_button(&self) -> bool {
        false
    }
}

impl HeadlessState {
    pub(crate) fn follow_pressed_surface(&mut self, serial: Serial) {
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        let Some(start_data) = pointer.grab_start_data() else {
            return;
        };
        let position = start_data
            .focus
            .as_ref()
            .and_then(|(surface, _)| self.surface_position(surface));
        if let Some(pressed_position) = position {
            let grab = HeldGrab::builder()
                .start_data(start_data)
                .held(PressedSurface { pressed_position })
                .build();
            pointer.set_grab(self, grab, serial, PointerFocusChange::Keep);
        }
    }

    fn surface_position(&self, surface: &WlSurface) -> Option<Point<f64, Logical>> {
        let lineage: Vec<_> = successors(Some(surface.clone()), get_parent).collect();
        let (root, descendants) = lineage.split_last()?;
        let (horizontal, vertical) = descendants.iter().map(surface_offset).fold(
            self.windows.surface_origin(root)?,
            |(horizontal, vertical), (right, down)| {
                (
                    horizontal.saturating_add(right),
                    vertical.saturating_add(down),
                )
            },
        );
        Some(Point::from((f64::from(horizontal), f64::from(vertical))))
    }
}
