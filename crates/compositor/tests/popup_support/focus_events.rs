use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_keyboard::{Event as KeyboardEvent, WlKeyboard};
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_popup::XdgPopup;
use wayland_protocols::xdg::shell::client::xdg_positioner::XdgPositioner;
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

#[derive(Builder)]
pub struct FocusEvents {
    #[builder(default)]
    pub history: Vec<Option<&'static str>>,
    pub latest_enter_serial: Option<u32>,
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
delegate_noop!(FocusEvents: ignore XdgPopup);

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
            _ => {}
        }
    }
}
