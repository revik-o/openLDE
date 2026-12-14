use std::os::unix::net::UnixStream;
use std::path::Path;

use wayland_client::protocol::wl_output::{Event as OutputEvent, Mode, WlOutput};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum};

use crate::registry_support::GlobalNames;

const OUTPUT_VERSION: u32 = 4;

type ModeAndScale = ((i32, i32), i32);

#[derive(Default)]
struct OutputState {
    pending: ModeAndScale,
    done: ModeAndScale,
}

pub struct BoundOutput {
    queue: EventQueue<OutputState>,
    state: OutputState,
}

impl BoundOutput {
    pub fn connect(socket_path: &Path) -> Result<Self, String> {
        let stream = UnixStream::connect(socket_path).map_err(|error| format!("{error:?}"))?;
        let connection = Connection::from_socket(stream).map_err(|error| format!("{error:?}"))?;
        let queue = connection.new_event_queue::<OutputState>();
        let _output: WlOutput = GlobalNames::collect(&connection)
            .and_then(|globals| globals.bind(&queue.handle(), OUTPUT_VERSION))
            .ok_or("no wl_output to bind")?;
        Ok(Self {
            queue,
            state: OutputState::default(),
        })
    }

    pub fn refresh(&mut self) -> Result<ModeAndScale, String> {
        self.queue
            .roundtrip(&mut self.state)
            .map_err(|error| format!("{error:?}"))?;
        Ok(self.state.done)
    }
}

impl Dispatch<WlOutput, ()> for OutputState {
    fn event(
        state: &mut Self,
        _output: &WlOutput,
        event: OutputEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            OutputEvent::Scale { factor } => state.pending.1 = factor,
            OutputEvent::Mode {
                flags: WEnum::Value(flags),
                width,
                height,
                ..
            } if flags.contains(Mode::Current) => state.pending.0 = (width, height),
            OutputEvent::Done => state.done = state.pending,
            _ => {}
        }
    }
}
