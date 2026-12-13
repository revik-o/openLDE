use std::fs::File;
use std::os::fd::OwnedFd;
use std::os::unix::fs::FileExt;

use bon::Builder;
use wayland_client::WEnum;
use wayland_client::protocol::wl_keyboard::{Event as KeyboardEvent, KeyState, WlKeyboard};
use wayland_client::protocol::wl_seat::WlSeat;

use crate::latest_serial::LatestSerial;
use crate::surface_logs::SurfaceLogs;

#[derive(Builder, Debug, Default)]
pub(crate) struct KeyboardEvents {
    seat: Option<WlSeat>,
    keyboard: Option<WlKeyboard>,
    #[builder(default)]
    logs: SurfaceLogs<(u32, bool)>,
    keymap_text: Option<String>,
    #[builder(default)]
    serials: LatestSerial,
    #[builder(default)]
    leave_count: usize,
}

impl KeyboardEvents {
    pub(crate) fn bound_to(seat: Option<WlSeat>, serials: LatestSerial) -> Self {
        Self::builder().maybe_seat(seat).serials(serials).build()
    }

    pub(crate) fn seat(&self) -> Option<&WlSeat> {
        self.seat.as_ref()
    }

    pub(crate) fn keymap_text(&self) -> Option<&str> {
        self.keymap_text.as_deref()
    }

    pub(crate) fn leave_count(&self) -> usize {
        self.leave_count
    }

    pub(crate) fn logs(&self) -> &SurfaceLogs<(u32, bool)> {
        &self.logs
    }

    pub(crate) fn logs_mutable(&mut self) -> &mut SurfaceLogs<(u32, bool)> {
        &mut self.logs
    }

    pub(crate) fn take_keyboard(&mut self, create: impl FnOnce() -> WlKeyboard) {
        self.keyboard.get_or_insert_with(create);
    }

    pub(crate) fn release(&self) {
        if let Some(keyboard) = &self.keyboard {
            keyboard.release();
        }
        if let Some(seat) = &self.seat {
            seat.release();
        }
    }

    pub(crate) fn apply(&mut self, event: KeyboardEvent) {
        match event {
            KeyboardEvent::Keymap {
                fd: descriptor,
                size,
                ..
            } => self.keymap_text = read_keymap(descriptor, size),
            KeyboardEvent::Enter {
                serial, surface, ..
            } => {
                self.serials.record(serial);
                self.logs.enter(&surface);
            }
            KeyboardEvent::Leave { .. } => {
                self.leave_count += 1;
                self.logs.leave();
            }
            KeyboardEvent::Key {
                serial, key, state, ..
            } => {
                self.serials.record(serial);
                self.record(key, state);
            }
            _ => {}
        }
    }

    fn record(&self, key: u32, state: WEnum<KeyState>) {
        let pressed = state == WEnum::Value(KeyState::Pressed);
        self.logs.record((key, pressed));
    }
}

fn read_keymap(descriptor: OwnedFd, size: u32) -> Option<String> {
    let mut bytes = vec![0; usize::try_from(size).ok()?];
    File::from(descriptor).read_exact_at(&mut bytes, 0).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    Some(text.trim_end_matches('\0').to_owned())
}
