use smithay::backend::input::InputTime;
use smithay::desktop::find_popup_root_surface;
use smithay::desktop::{PopupKeyboardGrab, PopupKind, PopupPointerGrab, PopupUngrabStrategy};
use smithay::input::Seat;
use smithay::input::pointer::Focus;
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::utils::{SERIAL_COUNTER, Serial};
use smithay::wayland::shell::xdg::PopupSurface;

use crate::compositor_state::HeadlessState;

impl HeadlessState {
    pub(crate) fn grab_popup(&mut self, (surface, seat): (PopupSurface, &WlSeat), serial: Serial) {
        let Some(seat) = Seat::<Self>::from_resource(seat) else {
            return;
        };
        let kind = PopupKind::Xdg(surface);
        let Ok(root) = find_popup_root_surface(&kind) else {
            return;
        };
        let Ok(mut grab) = self.popups.grab_popup(root, kind, &seat, serial) else {
            return;
        };
        self.popup_grab = Some(grab.clone());
        self.release_superseded_pointer_grab(&seat, serial);
        if let Some(keyboard) = seat.get_keyboard() {
            keyboard.set_focus(self, grab.current_grab(), serial);
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
        }
        if let Some(pointer) = seat.get_pointer() {
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
        } else {
            grab.ungrab(PopupUngrabStrategy::All);
        }
    }

    fn release_superseded_pointer_grab(&mut self, seat: &Seat<Self>, serial: Serial) {
        let superseded = seat
            .get_keyboard()
            .is_some_and(|keyboard| keyboard.has_grab(serial));
        if let Some(pointer) = seat.get_pointer().filter(|_| superseded) {
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        }
    }

    pub(crate) fn follow_ended_popup_grab(&mut self) {
        if self.popup_grab.take_if(|grab| grab.has_ended()).is_some() {
            self.synchronize_keyboard_focus();
        }
    }

    pub(crate) fn release_popup_grab(&mut self) {
        if let Some(mut grab) = self.popup_grab.take() {
            grab.ungrab(PopupUngrabStrategy::All);
        }
        if let Some(keyboard) = self.seat.get_keyboard() {
            keyboard.unset_grab(self);
        }
        if let Some(pointer) = self.seat.get_pointer() {
            pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        }
    }

    pub(crate) fn focus_is_outside_popup_grab(&self) -> bool {
        let Some(grab) = self.popup_grab.as_ref().filter(|grab| !grab.has_ended()) else {
            return false;
        };
        let grabbing = grab.current_grab().and_then(|surface| surface.client());
        let hovered = self
            .pointer_focus
            .as_ref()
            .and_then(|(surface, _)| surface.client());
        grabbing.map(|client| client.id()) != hovered.map(|client| client.id())
    }
}
