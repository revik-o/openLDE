use wayland_client::protocol::wl_keyboard::{Event as KeyboardEvent, WlKeyboard};
use wayland_client::protocol::wl_pointer::{Event as PointerWireEvent, WlPointer};
use wayland_client::protocol::wl_seat::{Capability, Event, WlSeat};
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum};

use crate::window_dispatch::WindowDispatch;

impl Dispatch<WlSeat, ()> for WindowDispatch {
    fn event(
        state: &mut Self,
        seat: &WlSeat,
        event: Event,
        _data: &(),
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        let Event::Capabilities {
            capabilities: WEnum::Value(capabilities),
        } = event
        else {
            return;
        };
        if capabilities.contains(Capability::Keyboard) {
            state
                .keyboard_mutable()
                .take_keyboard(|| seat.get_keyboard(queue, ()));
        }
        if capabilities.contains(Capability::Pointer) {
            state
                .pointer_mutable()
                .take_pointer(|| seat.get_pointer(queue, ()));
        }
    }
}

macro_rules! forward_events {
    ($proxy:ty, $event:ty, $target:ident) => {
        impl Dispatch<$proxy, ()> for WindowDispatch {
            fn event(
                state: &mut Self,
                _proxy: &$proxy,
                event: $event,
                _data: &(),
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
                state.$target().apply(event);
            }
        }
    };
}

forward_events!(WlKeyboard, KeyboardEvent, keyboard_mutable);
forward_events!(WlPointer, PointerWireEvent, pointer_mutable);
