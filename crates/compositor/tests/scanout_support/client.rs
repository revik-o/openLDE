use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, EventQueue, QueueHandle};
use wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1;
use wayland_protocols::xdg::shell::client::{xdg_toplevel::XdgToplevel, xdg_wm_base::XdgWmBase};

use super::buffer::{await_buffer, create_screen_sized_buffer};
use super::client_events::ClientEvents;
use super::screen::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::registry_support::GlobalNames;

const COMPOSITOR_VERSION: u32 = 4;
const SHELL_VERSION: u32 = 1;
const DMABUF_VERSION: u32 = 4;

type Globals = (WlCompositor, XdgWmBase, ZwpLinuxDmabufV1);

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct ScanoutClient {
    queue: EventQueue<ClientEvents>,
    events: ClientEvents,
    surface: WlSurface,
    toplevel: XdgToplevel,
    buffer: Option<WlBuffer>,
}

fn bind_globals(
    connection: &Connection,
    handle: &QueueHandle<ClientEvents>,
) -> Result<Globals, Box<dyn Error>> {
    let globals = GlobalNames::collect(connection).ok_or("no registry")?;
    Ok((
        globals
            .bind(handle, COMPOSITOR_VERSION)
            .ok_or("no wl_compositor global")?,
        globals
            .bind(handle, SHELL_VERSION)
            .ok_or("no xdg_wm_base global")?,
        globals
            .bind(handle, DMABUF_VERSION)
            .ok_or("no zwp_linux_dmabuf_v1 global")?,
    ))
}

impl ScanoutClient {
    pub fn open(socket_path: &Path, title: &str) -> Result<Self, Box<dyn Error>> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let mut queue = connection.new_event_queue::<ClientEvents>();
        let handle = queue.handle();
        let (compositor, shell, dmabuf) = bind_globals(&connection, &handle)?;
        let surface = compositor.create_surface(&handle, ());
        let xdg_surface = shell.get_xdg_surface(&surface, &handle, ());
        let toplevel = xdg_surface.get_toplevel(&handle, ());
        toplevel.set_title(title.to_owned());
        surface.commit();
        let mut events = ClientEvents::default();
        queue.roundtrip(&mut events)?;
        create_screen_sized_buffer(&dmabuf, &handle)?;
        let buffer = await_buffer(&mut queue, &mut events);
        let mut client = Self::builder()
            .queue(queue)
            .events(events)
            .surface(surface)
            .toplevel(toplevel)
            .maybe_buffer(buffer)
            .build();
        client.commit_buffer()?;
        Ok(client)
    }

    pub fn has_buffer(&self) -> bool {
        self.buffer.is_some()
    }

    pub fn request_frame_callback(&mut self) -> Result<(), Box<dyn Error>> {
        self.events.frame_done = false;
        self.surface.frame(&self.queue.handle(), ());
        self.commit_buffer()
    }

    pub fn frame_callback_done(&mut self) -> bool {
        self.queue.roundtrip(&mut self.events).is_ok() && self.events.frame_done
    }

    pub fn set_fullscreen(&mut self, wanted: bool) -> Result<(), Box<dyn Error>> {
        if wanted {
            self.toplevel.set_fullscreen(None);
        } else {
            self.toplevel.unset_fullscreen();
        }
        self.commit_buffer()
    }

    fn commit_buffer(&mut self) -> Result<(), Box<dyn Error>> {
        self.queue.roundtrip(&mut self.events)?;
        self.surface.attach(self.buffer.as_ref(), 0, 0);
        self.surface.damage_buffer(
            0,
            0,
            SCREEN_WIDTH.cast_signed(),
            SCREEN_HEIGHT.cast_signed(),
        );
        self.surface.commit();
        self.queue.roundtrip(&mut self.events)?;
        Ok(())
    }
}
