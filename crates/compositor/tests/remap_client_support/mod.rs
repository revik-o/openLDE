use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use wayland_client::protocol::{wl_buffer::WlBuffer, wl_shm::WlShm, wl_shm_pool::WlShmPool};
use wayland_client::{Connection, EventQueue, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::Event as ShellSurfaceEvent;

use crate::buffer_support::attach_buffer;
use crate::shell_events_support::ShellEvents;
use crate::toplevel_support::{NewToplevel, create_toplevel};

type ClientResult<Value> = Result<Value, Box<dyn Error>>;

delegate_noop!(ShellEvents: ignore WlBuffer);
delegate_noop!(ShellEvents: ignore WlShm);
delegate_noop!(ShellEvents: ignore WlShmPool);

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct RemapClient {
    queue: EventQueue<ShellEvents>,
    events: ShellEvents,
    objects: NewToplevel,
}

impl RemapClient {
    pub fn connect(socket_path: &Path, title: &str) -> ClientResult<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let queue = connection.new_event_queue::<ShellEvents>();
        let objects = create_toplevel(&connection, &queue)?;
        let client = Self::builder()
            .events(ShellEvents::default())
            .objects(objects)
            .queue(queue)
            .build();
        client.set_title(title);
        Ok(client)
    }

    pub fn set_title(&self, title: &str) {
        self.objects.toplevel.set_title(title.to_owned());
    }

    pub fn configures(&self) -> usize {
        self.events.configures.len()
    }

    pub fn map(&mut self, size: (i32, i32)) -> ClientResult<()> {
        self.commit()
            .and_then(|()| self.acknowledge_and_attach(size))
    }

    pub fn commit(&mut self) -> ClientResult<()> {
        self.objects.surface.commit();
        self.roundtrip()?;
        self.roundtrip()
    }

    pub fn acknowledge_and_attach(&mut self, size: (i32, i32)) -> ClientResult<()> {
        let latest = self.events.configures.pop();
        let Some(ShellSurfaceEvent::Configure { serial }) = latest else {
            return Err("no configure to acknowledge".into());
        };
        self.events.configures.clear();
        self.objects.shell_surface.ack_configure(serial);
        let shown = (&self.objects.shared_memory, &self.objects.surface);
        attach_buffer(shown, &self.queue.handle(), size)?;
        self.commit()
    }

    pub fn commit_null_buffer(&mut self) -> ClientResult<()> {
        self.objects.surface.attach(None, 0, 0);
        self.commit()
    }

    pub fn unmap(&mut self) -> ClientResult<()> {
        self.commit_null_buffer()?;
        self.events.configures.clear();
        Ok(())
    }

    pub fn recreate_toplevel(&mut self, title: &str) -> ClientResult<()> {
        self.objects.toplevel.destroy();
        self.roundtrip()?;
        self.events.configures.clear();
        let handle = self.queue.handle();
        self.objects.toplevel = self.objects.shell_surface.get_toplevel(&handle, ());
        self.set_title(title);
        self.roundtrip()
    }

    fn roundtrip(&mut self) -> ClientResult<()> {
        Ok(self.queue.roundtrip(&mut self.events).map(drop)?)
    }
}
