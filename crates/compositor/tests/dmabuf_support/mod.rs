mod buffer_request;
mod client_events;
mod client_result;
mod creation_answer;
mod feedback;

use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use tempfile::tempfile_in;
use wayland_client::{Connection, EventQueue};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::Flags, zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};

use crate::registry_support::GlobalNames;
use client_events::ClientEvents;

pub use buffer_request::BufferRequest;
pub use client_result::ClientResult;
pub use creation_answer::CreationAnswer;
pub use feedback::Feedback;

const DMABUF_VERSION: u32 = 4;

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct DmabufClient {
    connection: Connection,
    queue: EventQueue<ClientEvents>,
    events: ClientEvents,
    dmabuf: ZwpLinuxDmabufV1,
}

impl DmabufClient {
    pub fn connect(socket_path: &Path) -> ClientResult<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let queue = connection.new_event_queue::<ClientEvents>();
        let globals = GlobalNames::collect(&connection).ok_or("no registry")?;
        let dmabuf = globals
            .bind(&queue.handle(), DMABUF_VERSION)
            .ok_or("no zwp_linux_dmabuf_v1 global")?;
        Ok(Self::builder()
            .connection(connection)
            .queue(queue)
            .events(ClientEvents::default())
            .dmabuf(dmabuf)
            .build())
    }

    pub fn default_feedback(&mut self) -> ClientResult<Feedback> {
        self.events.feedback = Feedback::default();
        let handle = self.queue.handle();
        let requested = self.dmabuf.get_default_feedback(&handle, ());
        self.queue.roundtrip(&mut self.events)?;
        requested.destroy();
        Ok(self.events.feedback.clone())
    }

    pub fn create_buffer(&mut self, request: BufferRequest) -> ClientResult<CreationAnswer> {
        let plane = tempfile_in(env!("CARGO_TARGET_TMPDIR"))?;
        plane.set_len(request.file_length)?;
        self.events.answer = None;
        let parameters = self.dmabuf.create_params(&self.queue.handle(), ());
        let [high, low] = [
            request.modifier >> 32,
            request.modifier & u64::from(u32::MAX),
        ]
        .map(u32::try_from);
        parameters.add(plane.as_fd(), 0, 0, request.stride, high?, low?);
        parameters.create(
            request.width,
            request.height,
            request.format,
            Flags::empty(),
        );
        self.events.await_answer(&self.connection, &mut self.queue)
    }
}
