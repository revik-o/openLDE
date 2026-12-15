use std::sync::Mutex;

use openlde_window_management::WindowIdentifier;
use smithay::backend::input::InputTime;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::{SurfaceCachedState, ToplevelSurface};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;

#[derive(Default)]
struct FloatingGeometry(Mutex<Option<(i32, i32)>>);

impl HeadlessState {
    pub(crate) fn set_maximized(
        &mut self,
        window: WindowIdentifier,
        wanted: bool,
    ) -> Result<(), CompositorError> {
        if wanted {
            let usable_area = self
                .windows
                .frame(window)
                .and_then(|frame| self.outputs.usable_area_holding(frame))
                .ok_or(CompositorError::Unavailable)?;
            self.end_move_of(window);
            self.windows.maximize(window, usable_area);
        } else {
            self.windows.restore(window);
        }
        self.refresh_title_bars(None);
        self.announce_changes()
    }

    pub(crate) fn toggle_maximized(&mut self, window: WindowIdentifier) {
        let wanted = !self.windows.is_maximized(window);
        let _ = self.set_maximized(window, wanted);
    }

    pub(crate) fn follow_maximize_request(&mut self, toplevel: &ToplevelSurface, wanted: bool) {
        let changed = self
            .windows
            .identifier_of(toplevel.wl_surface())
            .filter(|&window| self.windows.is_maximized(window) != wanted)
            .is_some_and(|window| self.set_maximized(window, wanted).is_ok());
        if !changed && toplevel.is_initial_configure_sent() {
            toplevel.send_configure();
        }
    }

    pub(crate) fn holds_maximized(&self, toplevel: &ToplevelSurface) -> bool {
        self.windows
            .identifier_of(toplevel.wl_surface())
            .is_some_and(|window| self.windows.is_maximized(window))
    }

    fn end_move_of(&mut self, window: WindowIdentifier) {
        if self.dragged_window == Some(window)
            && let Some(pointer) = self.seat.get_pointer()
        {
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        }
    }
}

pub(crate) fn remember_floating_geometry(surface: &WlSurface) {
    with_states(surface, |states| {
        let size = states
            .cached_state
            .get::<SurfaceCachedState>()
            .current()
            .geometry
            .map(|geometry| (geometry.size.w, geometry.size.h));
        let floating = states
            .data_map
            .get_or_insert_threadsafe(FloatingGeometry::default);
        if let Ok(mut remembered) = floating.0.lock() {
            *remembered = size;
        }
    });
}

pub(crate) fn floating_geometry(surface: &WlSurface) -> Option<(i32, i32)> {
    with_states(surface, |states| {
        let floating = states.data_map.get::<FloatingGeometry>()?;
        floating.0.lock().ok().and_then(|remembered| *remembered)
    })
}
