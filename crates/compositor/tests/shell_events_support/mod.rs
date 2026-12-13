use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_registry::{Event as RegistryEvent, WlRegistry};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellSurfaceEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::{Event as ToplevelEvent, XdgToplevel};
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

const HIGHEST_SHELL_VERSION: u32 = 6;

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type UncommittedToplevel = (EventQueue<ShellEvents>, ShellEvents, WlSurface, XdgToplevel);

#[derive(Default, Builder)]
pub struct ShellEvents {
    compositor: Option<WlCompositor>,
    shell: Option<XdgWmBase>,
    pub configures: Vec<ShellSurfaceEvent>,
    pub capabilities: Vec<Vec<u8>>,
}

impl Dispatch<WlRegistry, u32> for ShellEvents {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: RegistryEvent,
        highest_shell_version: &u32,
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let RegistryEvent::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => state.compositor = Some(registry.bind(name, 1, queue, ())),
                "xdg_wm_base" => {
                    state.shell =
                        Some(registry.bind(name, version.min(*highest_shell_version), queue, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<XdgSurface, ()> for ShellEvents {
    fn event(
        state: &mut Self,
        _surface: &XdgSurface,
        event: ShellSurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        state.configures.push(event);
    }
}

impl Dispatch<XdgToplevel, ()> for ShellEvents {
    fn event(
        state: &mut Self,
        _toplevel: &XdgToplevel,
        event: ToplevelEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ToplevelEvent::WmCapabilities { capabilities } = event {
            state.capabilities.push(capabilities);
        }
    }
}

delegate_noop!(ShellEvents: ignore WlCompositor);
delegate_noop!(ShellEvents: ignore WlSurface);
delegate_noop!(ShellEvents: ignore XdgWmBase);

pub fn create_uncommitted_toplevel(socket_path: &Path) -> ClientResult<UncommittedToplevel> {
    let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
    let mut queue = connection.new_event_queue::<ShellEvents>();
    let handle = queue.handle();
    let _registry = connection
        .display()
        .get_registry(&handle, HIGHEST_SHELL_VERSION);
    let mut events = ShellEvents::default();
    queue.roundtrip(&mut events)?;
    let compositor = events.compositor.as_ref().ok_or("no wl_compositor")?;
    let shell = events.shell.as_ref().ok_or("no xdg_wm_base")?;
    let surface = compositor.create_surface(&handle, ());
    let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
    let toplevel = shell_surface.get_toplevel(&handle, ());
    Ok((queue, events, surface, toplevel))
}
