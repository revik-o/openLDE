use std::fs::File;
use std::os::fd::OwnedFd;
use std::os::unix::fs::FileExt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bon::Builder;
use wayland_client::protocol::wl_keyboard::{Event as KeyboardEvent, KeyState, WlKeyboard};
use wayland_client::protocol::wl_seat::{Capability, Event as SeatEvent, WlSeat};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum};

use crate::window_dispatch::WindowDispatch;

type Keys = Vec<(u32, bool)>;

#[derive(Clone, Debug, Default)]
pub(crate) struct ReceivedKeys {
    keys: Arc<Mutex<Keys>>,
}

impl ReceivedKeys {
    pub(crate) fn snapshot(&self) -> Keys {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Keys> {
        self.keys.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Builder, Debug, Default)]
pub(crate) struct KeyboardEvents {
    seat: Option<WlSeat>,
    keyboard: Option<WlKeyboard>,
    #[builder(default)]
    surfaces: Vec<(WlSurface, ReceivedKeys)>,
    focused: Option<ReceivedKeys>,
    keymap_text: Option<String>,
}

impl KeyboardEvents {
    pub(crate) fn bound_to(seat: Option<WlSeat>) -> Self {
        Self::builder().maybe_seat(seat).build()
    }

    pub(crate) fn keymap_text(&self) -> Option<&str> {
        self.keymap_text.as_deref()
    }

    pub(crate) fn watch(&mut self, surface: WlSurface, keys: ReceivedKeys) {
        self.surfaces.push((surface, keys));
    }

    pub(crate) fn release(&self) {
        if let Some(keyboard) = &self.keyboard {
            keyboard.release();
        }
        if let Some(seat) = &self.seat {
            seat.release();
        }
    }

    fn apply(&mut self, event: KeyboardEvent) {
        match event {
            KeyboardEvent::Keymap {
                fd: descriptor,
                size,
                ..
            } => self.keymap_text = read_keymap(descriptor, size),
            KeyboardEvent::Enter { surface, .. } => {
                self.focused = self.keys_of(&surface);
            }
            KeyboardEvent::Leave { .. } => self.focused = None,
            KeyboardEvent::Key { key, state, .. } => self.record(key, state),
            _ => {}
        }
    }

    fn keys_of(&self, surface: &WlSurface) -> Option<ReceivedKeys> {
        self.surfaces
            .iter()
            .find(|(watched, _)| watched == surface)
            .map(|(_, keys)| keys.clone())
    }

    fn record(&self, key: u32, state: WEnum<KeyState>) {
        if let Some(focused) = &self.focused {
            let pressed = state == WEnum::Value(KeyState::Pressed);
            focused.lock().push((key, pressed));
        }
    }
}

fn read_keymap(descriptor: OwnedFd, size: u32) -> Option<String> {
    let mut bytes = vec![0; usize::try_from(size).ok()?];
    File::from(descriptor).read_exact_at(&mut bytes, 0).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    Some(text.trim_end_matches('\0').to_owned())
}

impl Dispatch<WlSeat, ()> for WindowDispatch {
    fn event(
        state: &mut Self,
        seat: &WlSeat,
        event: SeatEvent,
        _data: &(),
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let SeatEvent::Capabilities {
            capabilities: WEnum::Value(capabilities),
        } = event
            && capabilities.contains(Capability::Keyboard)
        {
            state
                .keyboard_mutable()
                .keyboard
                .get_or_insert_with(|| seat.get_keyboard(queue, ()));
        }
    }
}

impl Dispatch<WlKeyboard, ()> for WindowDispatch {
    fn event(
        state: &mut Self,
        _keyboard: &WlKeyboard,
        event: KeyboardEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        state.keyboard_mutable().apply(event);
    }
}
