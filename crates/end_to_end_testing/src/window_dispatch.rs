use std::io::{Error as InputOutputError, ErrorKind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_callback::{Event as CallbackEvent, WlCallback};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_registry::{Event as RegistryEvent, WlRegistry};
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellSurfaceEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::{Event as ToplevelEvent, XdgToplevel};
use wayland_protocols::xdg::shell::client::xdg_wm_base::{Event as ShellEvent, XdgWmBase};

use crate::test_client_error::TestClientError;
use crate::window_configuration::WindowConfiguration;

type Configuration = Arc<Mutex<WindowConfiguration>>;

#[derive(Debug, Builder)]
pub(crate) struct WindowDispatch {
    compositor: Option<WlCompositor>,
    shell: Option<XdgWmBase>,
    shared_memory: Option<WlShm>,
    error: Option<TestClientError>,
}

impl WindowDispatch {
    pub(crate) fn take_error(&mut self) -> Result<(), TestClientError> {
        self.error.take().map_or(Ok(()), Err)
    }

    pub(crate) fn surface_globals(&self) -> Result<(&WlCompositor, &XdgWmBase), TestClientError> {
        Ok((
            self.compositor
                .as_ref()
                .ok_or_else(|| missing_global("wl_compositor"))?,
            self.shell
                .as_ref()
                .ok_or_else(|| missing_global("xdg_wm_base"))?,
        ))
    }

    pub(crate) fn shared_memory(&self) -> Result<&WlShm, TestClientError> {
        self.shared_memory
            .as_ref()
            .ok_or_else(|| missing_global("wl_shm"))
    }
}

impl Dispatch<WlRegistry, ()> for WindowDispatch {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: RegistryEvent,
        _data: &(),
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let RegistryEvent::Global {
            name, interface, ..
        } = event
        {
            match interface.as_str() {
                "wl_compositor" if state.compositor.is_none() => {
                    state.compositor = Some(registry.bind(name, 1, queue, ()));
                }
                "wl_shm" if state.shared_memory.is_none() => {
                    state.shared_memory = Some(registry.bind(name, 1, queue, ()));
                }
                "xdg_wm_base" if state.shell.is_none() => {
                    state.shell = Some(registry.bind(name, 1, queue, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<WlCallback, Arc<AtomicBool>> for WindowDispatch {
    fn event(
        _state: &mut Self,
        _callback: &WlCallback,
        _event: CallbackEvent,
        finished: &Arc<AtomicBool>,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        finished.store(true, Ordering::Relaxed);
    }
}

impl Dispatch<XdgWmBase, ()> for WindowDispatch {
    fn event(
        _state: &mut Self,
        shell: &XdgWmBase,
        event: ShellEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ShellEvent::Ping { serial } = event {
            shell.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, Configuration> for WindowDispatch {
    fn event(
        state: &mut Self,
        surface: &XdgSurface,
        event: ShellSurfaceEvent,
        configuration: &Configuration,
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let ShellSurfaceEvent::Configure { serial } = event {
            surface.ack_configure(serial);
            let result = state.shared_memory().and_then(|shared_memory| {
                WindowConfiguration::lock(configuration).apply(shared_memory, queue)
            });
            if let Err(error) = result {
                state.error.get_or_insert(error);
            }
        }
    }
}

impl Dispatch<XdgToplevel, Configuration> for WindowDispatch {
    fn event(
        _state: &mut Self,
        _toplevel: &XdgToplevel,
        event: ToplevelEvent,
        configuration: &Configuration,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let mut configuration = WindowConfiguration::lock(configuration);
        match event {
            ToplevelEvent::Configure { width, height, .. } => {
                configuration.stage_size((width, height));
            }
            ToplevelEvent::Close => configuration.request_close(),
            _ => {}
        }
    }
}

delegate_noop!(WindowDispatch: ignore WlCompositor);
delegate_noop!(WindowDispatch: ignore WlShm);
delegate_noop!(WindowDispatch: ignore WlShmPool);
delegate_noop!(WindowDispatch: ignore WlBuffer);
delegate_noop!(WindowDispatch: ignore WlSurface);

fn missing_global(interface: &str) -> TestClientError {
    TestClientError::InputOutput(InputOutputError::new(
        ErrorKind::NotFound,
        format!("missing required Wayland global: {interface}"),
    ))
}
