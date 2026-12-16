use std::sync::Mutex;

use openlde_window_management::WindowIdentifier;
use smithay::backend::input::InputTime;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::{SurfaceCachedState, ToplevelSurface};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;

#[derive(Clone, Copy)]
struct FloatingSize((i32, i32));

struct Remembered<Value>(Mutex<Option<Value>>);

impl HeadlessState {
    pub(crate) fn set_maximized(
        &mut self,
        window: WindowIdentifier,
        wanted: bool,
    ) -> Result<(), CompositorError> {
        if self.windows.is_fullscreen(window) {
            return Err(CompositorError::Unavailable);
        }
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

    pub(crate) fn holds_covering(&self, toplevel: &ToplevelSurface) -> bool {
        self.windows
            .identifier_of(toplevel.wl_surface())
            .is_some_and(|window| self.windows.is_covering(window))
    }

    pub(crate) fn end_move_of(&mut self, window: WindowIdentifier) {
        if self.dragged_window == Some(window)
            && let Some(pointer) = self.seat.get_pointer()
        {
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        }
    }
}

pub(crate) fn remember_floating_geometry(surface: &WlSurface) {
    let size = with_states(surface, |states| {
        states
            .cached_state
            .get::<SurfaceCachedState>()
            .current()
            .geometry
            .map(|geometry| FloatingSize((geometry.size.w, geometry.size.h)))
    });
    remember(surface, size);
}

pub(crate) fn floating_geometry(surface: &WlSurface) -> Option<(i32, i32)> {
    recall::<FloatingSize>(surface).map(|FloatingSize(size)| size)
}

pub(crate) fn remember<Value: Send + 'static>(surface: &WlSurface, value: Option<Value>) {
    with_states(surface, |states| {
        let slot = states
            .data_map
            .get_or_insert_threadsafe(|| Remembered::<Value>(Mutex::new(None)));
        if let Ok(mut remembered) = slot.0.lock() {
            *remembered = value;
        }
    });
}

pub(crate) fn recall<Value: Clone + Send + 'static>(surface: &WlSurface) -> Option<Value> {
    with_states(surface, |states| {
        let slot = states.data_map.get::<Remembered<Value>>()?;
        slot.0.lock().ok().and_then(|remembered| remembered.clone())
    })
}
