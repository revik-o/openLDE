use std::io::{Error as InputOutputError, ErrorKind};
use std::sync::{Arc, Mutex};

use bon::Builder;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_output::WlOutput;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1;
use wayland_protocols::wp::presentation_time::client::wp_presentation::WpPresentation;
use wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_decoration_manager_v1::ZxdgDecorationManagerV1;
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellSurfaceEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::{
    Event as ToplevelEvent, State, XdgToplevel,
};
use wayland_protocols::xdg::shell::client::xdg_wm_base::{Event as ShellEvent, XdgWmBase};

use crate::connection_wait::ClientConnection;
use crate::cursor_membership::{CursorMembership, OutputNames, bind_outputs};
use crate::cursor_requests::CursorSurface;
use crate::frame_requests::FrameRequests;
use crate::keyboard_events::KeyboardEvents;
use crate::pointer_events::PointerEvents;
use crate::popup_site::PopupSite;
use crate::registry_watch::RegistryWatch;
use crate::selections::Selections;
use crate::test_client_error::TestClientError;
use crate::window_configuration::WindowConfiguration;

type Configuration = Arc<Mutex<WindowConfiguration>>;

#[derive(Debug, Builder)]
pub(crate) struct WindowDispatch {
    compositor: Option<WlCompositor>,
    subcompositor: Option<WlSubcompositor>,
    shell: Option<XdgWmBase>,
    shared_memory: Option<WlShm>,
    presentation: Option<WpPresentation>,
    viewporter: Option<WpViewporter>,
    decoration_manager: Option<ZxdgDecorationManagerV1>,
    cursor_shape_manager: Option<WpCursorShapeManagerV1>,
    #[builder(default)]
    cursor_surface: CursorSurface,
    #[builder(default)]
    cursor_badge: CursorSurface,
    #[builder(default)]
    output_names: OutputNames,
    error: Option<TestClientError>,
    connection: Option<ClientConnection>,
    #[builder(default)]
    keyboard: KeyboardEvents,
    #[builder(default)]
    pointer: PointerEvents,
    #[builder(default)]
    selections: Selections,
    #[builder(default)]
    cursor_frames: FrameRequests,
}

impl WindowDispatch {
    pub(crate) fn bind_globals(
        &mut self,
        registry_watch: &RegistryWatch,
        handle: &QueueHandle<Self>,
    ) {
        self.compositor = registry_watch.bind(handle, 1..=1).ok();
        self.shared_memory = registry_watch.bind(handle, 1..=1).ok();
        self.subcompositor = registry_watch.bind(handle, 1..=1).ok();
        self.shell = registry_watch.bind(handle, 1..=3).ok();
        self.presentation = registry_watch.bind(handle, 1..=1).ok();
        self.viewporter = registry_watch.bind(handle, 1..=1).ok();
        self.decoration_manager = registry_watch.bind(handle, 1..=1).ok();
        self.cursor_shape_manager = registry_watch.bind(handle, 1..=1).ok();
        self.cursor_frames = FrameRequests::builder()
            .maybe_presentation(self.presentation.clone())
            .build();
        bind_outputs(registry_watch, handle);
        let seat: Option<WlSeat> = registry_watch.bind(handle, 5..=7).ok();
        self.selections = seat
            .as_ref()
            .map(|seat| Selections::bind(registry_watch, seat, handle))
            .unwrap_or_default();
        self.keyboard = KeyboardEvents::bound_to(seat, self.pointer.serials().clone());
    }

    pub(crate) fn popup_site(&self) -> Result<PopupSite, TestClientError> {
        let (compositor, shell) = self.surface_globals()?;
        let connection = self
            .connection
            .clone()
            .ok_or_else(|| missing_global("wl_display"))?;
        Ok(PopupSite::builder()
            .compositor(compositor.clone())
            .shell(shell.clone())
            .shared_memory(self.shared_memory()?.clone())
            .maybe_seat(self.keyboard.seat().cloned())
            .connection(connection)
            .pointer_logs(self.pointer.logs().clone())
            .key_logs(self.keyboard.logs().clone())
            .serials(self.pointer.serials().clone())
            .build())
    }

    pub(crate) fn selections(&self) -> &Selections {
        &self.selections
    }

    pub(crate) fn cursor_frames(&self) -> &FrameRequests {
        &self.cursor_frames
    }

    pub(crate) fn cursor_surface_slot(&mut self) -> &mut CursorSurface {
        &mut self.cursor_surface
    }

    pub(crate) fn cursor_badge_slot(&mut self) -> &mut CursorSurface {
        &mut self.cursor_badge
    }

    pub(crate) fn output_named(&self, name: &str) -> Option<&WlOutput> {
        self.output_names.output_named(name)
    }

    pub(crate) fn output_names_mutable(&mut self) -> &mut OutputNames {
        &mut self.output_names
    }

    pub(crate) fn cursor_output_names(&self) -> Vec<String> {
        self.names_entered_by(&self.cursor_surface)
    }

    pub(crate) fn cursor_badge_output_names(&self) -> Vec<String> {
        self.names_entered_by(&self.cursor_badge)
    }

    fn names_entered_by(&self, slot: &CursorSurface) -> Vec<String> {
        slot.as_ref()
            .and_then(|surface| surface.data::<CursorMembership>())
            .map(|membership| membership.names(&self.output_names))
            .unwrap_or_default()
    }

    pub(crate) fn keyboard(&self) -> &KeyboardEvents {
        &self.keyboard
    }

    pub(crate) fn keyboard_mutable(&mut self) -> &mut KeyboardEvents {
        &mut self.keyboard
    }

    pub(crate) fn pointer(&self) -> &PointerEvents {
        &self.pointer
    }

    pub(crate) fn pointer_mutable(&mut self) -> &mut PointerEvents {
        &mut self.pointer
    }

    pub(crate) fn take_error(&mut self) -> Result<(), TestClientError> {
        self.error.take().map_or(Ok(()), Err)
    }

    pub(crate) fn presentation(&self) -> Option<&WpPresentation> {
        self.presentation.as_ref()
    }

    pub(crate) fn viewporter(&self) -> Option<&WpViewporter> {
        self.viewporter.as_ref()
    }

    pub(crate) fn decoration_manager(&self) -> Option<&ZxdgDecorationManagerV1> {
        self.decoration_manager.as_ref()
    }

    pub(crate) fn cursor_shape_manager(&self) -> Option<&WpCursorShapeManagerV1> {
        self.cursor_shape_manager.as_ref()
    }

    pub(crate) fn shell(&self) -> Option<&XdgWmBase> {
        self.shell.as_ref()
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

    pub(crate) fn subcompositor(&self) -> Option<&WlSubcompositor> {
        self.subcompositor.as_ref()
    }

    pub(crate) fn shared_memory(&self) -> Result<&WlShm, TestClientError> {
        self.shared_memory
            .as_ref()
            .ok_or_else(|| missing_global("wl_shm"))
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
            if WindowConfiguration::lock(configuration).hold(serial) {
                return;
            }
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
            ToplevelEvent::Configure {
                width,
                height,
                states,
            } => {
                configuration.stage_size((width, height));
                configuration.record_maximized(holds_maximized(&states));
                configuration.stage_states(states);
            }
            ToplevelEvent::Close => configuration.request_close(),
            _ => {}
        }
    }
}

fn holds_maximized(states: &[u8]) -> bool {
    let maximized = u32::from(State::Maximized).to_ne_bytes();
    states.as_chunks::<4>().0.contains(&maximized)
}

pub(crate) fn missing_global(interface: &str) -> TestClientError {
    TestClientError::InputOutput(InputOutputError::new(
        ErrorKind::NotFound,
        format!("missing required Wayland global: {interface}"),
    ))
}
