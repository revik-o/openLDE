pub mod announcement;
pub mod edge_resize;

use std::mem::take;
use std::os::unix::net::UnixStream;
use std::path::Path;

use wayland_client::protocol::wl_output::{Event as OutputEvent, WlOutput};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{Event as LogicalEvent, ZxdgOutputV1},
};

use crate::registry_support::GlobalNames;
use announcement::Announcement;

const OUTPUT_VERSION: u32 = 4;
const OUTPUT_MANAGER_VERSION: u32 = 3;

#[derive(Default)]
struct Announcements {
    heard: Vec<Announcement>,
}

pub struct LastOutput {
    queue: EventQueue<Announcements>,
    announcements: Announcements,
}

impl LastOutput {
    pub fn bind(socket_path: &Path) -> Option<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path).ok()?).ok()?;
        let queue = connection.new_event_queue::<Announcements>();
        let globals = GlobalNames::collect(&connection)?;
        let output: WlOutput = globals.bind(&queue.handle(), OUTPUT_VERSION)?;
        let manager: ZxdgOutputManagerV1 = globals.bind(&queue.handle(), OUTPUT_MANAGER_VERSION)?;
        let _logical = manager.get_xdg_output(&output, &queue.handle(), ());
        Some(Self {
            queue,
            announcements: Announcements::default(),
        })
    }

    pub fn heard(&mut self) -> Option<Vec<Announcement>> {
        self.queue.roundtrip(&mut self.announcements).ok()?;
        Some(take(&mut self.announcements.heard))
    }
}

impl Dispatch<WlOutput, ()> for Announcements {
    fn event(
        state: &mut Self,
        _output: &WlOutput,
        event: OutputEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let announcement = match event {
            OutputEvent::Name { name } => Announcement::Name(name),
            OutputEvent::Geometry { x, y, .. } => Announcement::Geometry(x, y),
            OutputEvent::Done => Announcement::Done,
            _ => return,
        };
        state.heard.push(announcement);
    }
}

impl Dispatch<ZxdgOutputV1, ()> for Announcements {
    fn event(
        state: &mut Self,
        _output: &ZxdgOutputV1,
        event: LogicalEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let LogicalEvent::LogicalPosition { x, y } = event {
            state.heard.push(Announcement::LogicalPosition(x, y));
        }
    }
}

delegate_noop!(Announcements: ignore ZxdgOutputManagerV1);
