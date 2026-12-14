use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_keyboard::{Event as KeyboardEvent, KeyState, WlKeyboard};
use wayland_client::protocol::wl_pointer::{ButtonState, Event as PointerEvent, WlPointer};
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_popup::{Event as PopupEvent, XdgPopup};
use wayland_protocols::xdg::shell::client::xdg_positioner::XdgPositioner;
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

#[derive(Builder)]
pub struct FocusEvents {
    #[builder(default)]
    pub history: Vec<Option<&'static str>>,
    pub latest_enter_serial: Option<u32>,
    pub latest_press_serial: Option<u32>,
    pub latest_release_serial: Option<u32>,
    #[builder(default)]
    pub dismissed_popups: usize,
    #[builder(default)]
    pub configured: bool,
    #[builder(default)]
    pub labels: Vec<(WlSurface, &'static str)>,
}

delegate_noop!(FocusEvents: ignore WlSurface);
delegate_noop!(FocusEvents: ignore WlCompositor);
delegate_noop!(FocusEvents: ignore WlSeat);
delegate_noop!(FocusEvents: ignore WlShm);
delegate_noop!(FocusEvents: ignore WlShmPool);
delegate_noop!(FocusEvents: ignore WlBuffer);
delegate_noop!(FocusEvents: ignore XdgWmBase);
delegate_noop!(FocusEvents: ignore XdgPositioner);
delegate_noop!(FocusEvents: ignore XdgToplevel);

impl Dispatch<XdgPopup, ()> for FocusEvents {
    fn event(
        events: &mut Self,
        _popup: &XdgPopup,
        event: PopupEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let PopupEvent::PopupDone = event {
            events.dismissed_popups += 1;
        }
    }
}

impl Dispatch<XdgSurface, ()> for FocusEvents {
    fn event(
        events: &mut Self,
        shell_surface: &XdgSurface,
        event: ShellEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ShellEvent::Configure { serial } = event {
            shell_surface.ack_configure(serial);
            events.configured = true;
        }
    }
}

impl Dispatch<WlKeyboard, ()> for FocusEvents {
    fn event(
        events: &mut Self,
        _keyboard: &WlKeyboard,
        event: KeyboardEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            KeyboardEvent::Enter {
                serial, surface, ..
            } => {
                events.latest_enter_serial = Some(serial);
                let label = events
                    .labels
                    .iter()
                    .find(|(candidate, _)| *candidate == surface)
                    .map(|(_, label)| *label);
                events.history.push(label);
            }
            KeyboardEvent::Leave { .. } => events.history.push(None),
            KeyboardEvent::Key {
                serial,
                state: WEnum::Value(KeyState::Pressed),
                ..
            } => events.latest_press_serial = Some(serial),
            _ => {}
        }
    }
}

impl Dispatch<WlPointer, ()> for FocusEvents {
    fn event(
        events: &mut Self,
        _pointer: &WlPointer,
        event: PointerEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            PointerEvent::Button {
                serial,
                state: WEnum::Value(ButtonState::Pressed),
                ..
            } => events.latest_press_serial = Some(serial),
            PointerEvent::Button {
                serial,
                state: WEnum::Value(ButtonState::Released),
                ..
            } => events.latest_release_serial = Some(serial),
            _ => {}
        }
    }
}
