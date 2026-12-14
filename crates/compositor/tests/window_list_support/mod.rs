use std::error::Error;
use std::fs::File;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellSurfaceEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use crate::registry_support::GlobalNames;

pub const WIDTH: i32 = 320;
pub const HEIGHT: i32 = 200;
const STRIDE: i32 = WIDTH * 4;
const BUFFER_BYTES: i32 = STRIDE * HEIGHT;

type ClientResult<Value> = Result<Value, Box<dyn Error>>;

#[derive(Default)]
struct RenamableEvents {
    configure_serial: Option<u32>,
}

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct RenamableWindow {
    queue: EventQueue<RenamableEvents>,
    toplevel: XdgToplevel,
    surface: WlSurface,
}

impl RenamableWindow {
    pub fn map(
        socket_path: &Path,
        title: &str,
        application_identifier: &str,
    ) -> ClientResult<Self> {
        let directory = socket_path.parent().ok_or("no socket directory")?;
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let globals = GlobalNames::collect(&connection).ok_or("no registry")?;
        let mut queue = connection.new_event_queue::<RenamableEvents>();
        let handle = queue.handle();
        let mut events = RenamableEvents::default();
        let compositor: WlCompositor = globals.bind(&handle, 1).ok_or("no compositor")?;
        let shared_memory: WlShm = globals.bind(&handle, 1).ok_or("no shared memory")?;
        let shell: XdgWmBase = globals.bind(&handle, 1).ok_or("no shell")?;
        let surface = compositor.create_surface(&handle, ());
        let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
        let toplevel = shell_surface.get_toplevel(&handle, ());
        toplevel.set_title(title.to_owned());
        toplevel.set_app_id(application_identifier.to_owned());
        surface.commit();
        queue.roundtrip(&mut events)?;
        shell_surface.ack_configure(events.configure_serial.ok_or("no configure")?);
        surface.attach(
            Some(&blank_buffer(&shared_memory, &handle, directory)?),
            0,
            0,
        );
        surface.commit();
        queue.roundtrip(&mut events)?;
        Ok(Self::builder()
            .queue(queue)
            .toplevel(toplevel)
            .surface(surface)
            .build())
    }

    pub fn rename(&mut self, title: &str) -> ClientResult<()> {
        self.toplevel.set_title(title.to_owned());
        self.process_requests()
    }

    pub fn destroy_surface(&mut self) -> ClientResult<()> {
        self.surface.destroy();
        self.process_requests()
    }

    pub fn destroy_toplevel(&self) {
        self.toplevel.destroy();
    }

    pub fn process_requests(&mut self) -> ClientResult<()> {
        self.queue.roundtrip(&mut RenamableEvents::default())?;
        Ok(())
    }
}

impl Dispatch<XdgSurface, ()> for RenamableEvents {
    fn event(
        state: &mut Self,
        _surface: &XdgSurface,
        event: ShellSurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ShellSurfaceEvent::Configure { serial } = event {
            state.configure_serial = Some(serial);
        }
    }
}

delegate_noop!(RenamableEvents: ignore WlBuffer);
delegate_noop!(RenamableEvents: ignore WlCompositor);
delegate_noop!(RenamableEvents: ignore WlShm);
delegate_noop!(RenamableEvents: ignore WlShmPool);
delegate_noop!(RenamableEvents: ignore WlSurface);
delegate_noop!(RenamableEvents: ignore XdgToplevel);
delegate_noop!(RenamableEvents: ignore XdgWmBase);

fn blank_buffer(
    shared_memory: &WlShm,
    handle: &QueueHandle<RenamableEvents>,
    directory: &Path,
) -> ClientResult<WlBuffer> {
    let backing = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join("renamable-buffer"))?;
    backing.set_len(u64::try_from(BUFFER_BYTES)?)?;
    let pool = shared_memory.create_pool(backing.as_fd(), BUFFER_BYTES, handle, ());
    Ok(pool.create_buffer(0, WIDTH, HEIGHT, STRIDE, Format::Argb8888, handle, ()))
}
