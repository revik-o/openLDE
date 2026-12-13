use smithay::backend::input::InputTime;
use smithay::desktop::find_popup_root_surface;
use smithay::desktop::{PopupGrab, PopupKeyboardGrab, PopupPointerGrab};
use smithay::desktop::{PopupKind, PopupUngrabStrategy};
use smithay::input::Seat;
use smithay::input::pointer::Focus;
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::utils::{SERIAL_COUNTER, Serial};
use smithay::wayland::shell::xdg::PopupSurface;

use crate::compositor_state::HeadlessState;

impl HeadlessState {
    pub(crate) fn grab_popup(&mut self, (surface, seat): (PopupSurface, &WlSeat), serial: Serial) {
        if !self.authorizes_popup_grab(&surface, serial) {
            surface.send_popup_done();
            return;
        }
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

    fn authorizes_popup_grab(&mut self, surface: &PopupSurface, serial: Serial) -> bool {
        let Some(client) = surface.wl_surface().client().map(|client| client.id()) else {
            return false;
        };
        let held = self
            .open_popup_grab()
            .filter(|grab| grabbing_client(grab).as_ref() == Some(&client));
        let holds_grab = held.is_some();
        let continues = held.is_some_and(|grab| grab.serial() == serial);
        self.recent_press.spend((serial, &client), holds_grab) || continues
    }

    fn open_popup_grab(&self) -> Option<&PopupGrab<Self>> {
        self.popup_grab.as_ref().filter(|grab| !grab.has_ended())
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
        let Some(grab) = self.open_popup_grab() else {
            return false;
        };
        let hovered = self
            .pointer_focus
            .as_ref()
            .and_then(|(surface, _)| surface.client());
        grabbing_client(grab) != hovered.map(|client| client.id())
    }
}

fn grabbing_client(grab: &PopupGrab<HeadlessState>) -> Option<ClientId> {
    let surface = grab.current_grab()?;
    surface.client().map(|client| client.id())
}
