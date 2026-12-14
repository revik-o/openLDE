use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use openlde_compositor::{DecorationMode as CompositorMode, RunningCompositor};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, WEnum,
    backend::protocol::ProtocolError,
    delegate_noop,
    protocol::{
        wl_buffer::WlBuffer, wl_compositor::WlCompositor, wl_shm::WlShm, wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::xdg::decoration::zv1::client::{
    zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
    zxdg_toplevel_decoration_v1::{Event as DecorationEvent, Mode, ZxdgToplevelDecorationV1},
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{Event as ShellSurfaceEvent, XdgSurface},
    xdg_toplevel::XdgToplevel,
    xdg_wm_base::XdgWmBase,
};

use crate::buffer_support::attach_buffer;
use crate::registry_support::GlobalNames;
use crate::support::start_compositor;
use crate::temporary_compositor::TemporaryCompositor;
use crate::toplevel_support::create_toplevel;

const WIDTH: i32 = 200;
const HEIGHT: i32 = 120;

type ClientResult<Value> = Result<Value, Box<dyn Error>>;

#[derive(Default)]
struct ClientEvents {
    unanswered_configure: Option<u32>,
    configured_mode: Option<Mode>,
}

impl Dispatch<XdgSurface, ()> for ClientEvents {
    fn event(
        state: &mut Self,
        _: &XdgSurface,
        event: ShellSurfaceEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ShellSurfaceEvent::Configure { serial } = event {
            state.unanswered_configure = Some(serial);
        }
    }
}

impl Dispatch<ZxdgToplevelDecorationV1, ()> for ClientEvents {
    fn event(
        state: &mut Self,
        _: &ZxdgToplevelDecorationV1,
        event: DecorationEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        state.configured_mode = match event {
            DecorationEvent::Configure {
                mode: WEnum::Value(mode),
            } => Some(mode),
            _ => state.configured_mode,
        };
    }
}

delegate_noop!(ClientEvents: ignore WlBuffer);
delegate_noop!(ClientEvents: ignore WlCompositor);
delegate_noop!(ClientEvents: ignore WlShm);
delegate_noop!(ClientEvents: ignore WlShmPool);
delegate_noop!(ClientEvents: ignore WlSurface);
delegate_noop!(ClientEvents: ignore XdgToplevel);
delegate_noop!(ClientEvents: ignore XdgWmBase);
delegate_noop!(ClientEvents: ignore ZxdgDecorationManagerV1);

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct DecorationClient {
    connection: Connection,
    queue: EventQueue<ClientEvents>,
    events: ClientEvents,
    shared_memory: WlShm,
    manager: ZxdgDecorationManagerV1,
    surface: WlSurface,
    shell_surface: XdgSurface,
    toplevel: XdgToplevel,
    decoration: Option<ZxdgToplevelDecorationV1>,
}

impl DecorationClient {
    pub fn connect(socket_path: &Path, title: &str) -> ClientResult<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let queue = connection.new_event_queue::<ClientEvents>();
        let client = create_toplevel(&connection, &queue)?;
        client.toplevel.set_title(title.to_owned());
        let globals = GlobalNames::collect(&connection).ok_or("no registry")?;
        let manager = globals.bind(&queue.handle(), 1);
        Ok(Self::builder()
            .connection(connection)
            .events(ClientEvents::default())
            .shared_memory(client.shared_memory)
            .manager(manager.ok_or("no decoration manager")?)
            .queue(queue)
            .surface(client.surface)
            .shell_surface(client.shell_surface)
            .toplevel(client.toplevel)
            .build())
    }

    pub fn decorate(&mut self) {
        let handle = self.queue.handle();
        let decoration = self
            .manager
            .get_toplevel_decoration(&self.toplevel, &handle, ());
        self.decoration = Some(decoration);
    }

    pub fn request_mode(&mut self, mode: Mode) -> ClientResult<()> {
        self.send_to_decoration(|decoration| decoration.set_mode(mode))
    }

    pub fn unset_mode(&mut self) -> ClientResult<()> {
        self.send_to_decoration(ZxdgToplevelDecorationV1::unset_mode)
    }

    fn send_to_decoration(
        &mut self,
        send: impl FnOnce(&ZxdgToplevelDecorationV1),
    ) -> ClientResult<()> {
        send(self.decoration.as_ref().ok_or("no decoration")?);
        self.roundtrip()
    }

    pub fn configured_mode(&self) -> Option<Mode> {
        self.events.configured_mode
    }

    pub fn show(&mut self) -> ClientResult<()> {
        self.commit()?;
        self.roundtrip()?;
        self.acknowledge()?;
        let shown = (&self.shared_memory, &self.surface);
        attach_buffer(shown, &self.queue.handle(), (WIDTH, HEIGHT))?;
        self.commit()
    }

    pub fn forget_configured_mode(&mut self) {
        self.events.configured_mode = None;
    }

    pub fn unmap(&mut self) -> ClientResult<()> {
        self.events.unanswered_configure = None;
        self.surface.attach(None, 0, 0);
        self.commit()
    }

    pub fn destroy_decoration(&mut self) {
        self.decoration
            .take()
            .into_iter()
            .for_each(|decoration| decoration.destroy());
    }

    pub fn acknowledge(&mut self) -> ClientResult<()> {
        let serial = self
            .events
            .unanswered_configure
            .take()
            .ok_or("no configure to acknowledge")?;
        self.shell_surface.ack_configure(serial);
        self.roundtrip()
    }

    pub fn commit(&mut self) -> ClientResult<()> {
        self.surface.commit();
        self.roundtrip()
            .map_err(|error| format!("after a commit: {error}").into())
    }

    pub fn roundtrip(&mut self) -> ClientResult<()> {
        Ok(self.queue.roundtrip(&mut self.events).map(drop)?)
    }

    pub fn protocol_error(&self) -> Option<ProtocolError> {
        self.connection.protocol_error()
    }
}

pub fn mapped_and_mode(running: &RunningCompositor) -> Option<(bool, CompositorMode)> {
    running
        .toplevel_snapshots()
        .ok()?
        .first()
        .map(|snapshot| (snapshot.is_mapped(), snapshot.decoration_mode()))
}

pub fn show_server_side_window(name: &str) -> Option<(TemporaryCompositor, DecorationClient)> {
    let running = start_compositor(name).ok()?;
    let mut client = DecorationClient::connect(running.socket_path(), name).ok()?;
    client.decorate();
    client.show().ok()?;
    let shown = mapped_and_mode(&running) == Some((true, CompositorMode::ServerSide));
    shown.then_some((running, client))
}
