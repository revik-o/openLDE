use openlde_configuration::KeyboardLayout;
use smithay::input::keyboard::XkbConfig;
use smithay::input::pointer::CursorImageStatus;
use smithay::input::tablet::TabletSeatHandler;
use smithay::input::{Seat, SeatHandler, SeatState};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::SERIAL_COUNTER;
use smithay::wayland::pointer_constraints::PointerConstraintsHandler;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;

const REPEAT_DELAY_MILLISECONDS: i32 = 600;
const REPEATS_PER_SECOND: i32 = 25;

impl SeatHandler for HeadlessState {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        self.follow_selection_focus(seat, focused);
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        self.cursor.show(image);
    }
}

impl PointerConstraintsHandler for HeadlessState {}

impl TabletSeatHandler for HeadlessState {
    type ToolFocus = WlSurface;
}

impl HeadlessState {
    pub(crate) fn add_keyboard(&mut self, layout: &KeyboardLayout) -> Result<(), CompositorError> {
        let names = [&layout.layout, &layout.variant, &layout.options];
        if names.iter().any(|name| name.contains('\0')) {
            return Err(CompositorError::Unavailable);
        }
        let keymap = XkbConfig {
            layout: &layout.layout,
            variant: &layout.variant,
            options: Some(layout.options.clone()),
            ..XkbConfig::default()
        };
        self.seat
            .add_keyboard(keymap, REPEAT_DELAY_MILLISECONDS, REPEATS_PER_SECOND)
            .map(drop)
            .map_err(|_| CompositorError::Unavailable)
    }

    pub(crate) fn synchronize_keyboard_focus(&mut self) {
        let focused = self.windows.focused_surface().cloned();
        self.set_keyboard_focus(focused);
    }

    fn set_keyboard_focus(&mut self, surface: Option<WlSurface>) {
        let Some(keyboard) = self.seat.get_keyboard() else {
            return;
        };
        let cleared = surface.is_none();
        keyboard.set_focus(self, surface, SERIAL_COUNTER.next_serial());
        if cleared {
            let seat = self.seat.clone();
            self.follow_selection_focus(&seat, None);
        }
    }
}

impl Drop for HeadlessState {
    fn drop(&mut self) {
        self.release_popup_grab();
        self.set_keyboard_focus(None);
        self.clear_pointer_focus();
        self.clear_selections();
    }
}
