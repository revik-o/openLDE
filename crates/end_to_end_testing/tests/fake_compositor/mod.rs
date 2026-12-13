#![expect(
    dead_code,
    reason = "each test binary uses only a part of the shared fake compositor"
)]

pub mod alive_count;
mod announce;
mod buffer_data;
mod committed_buffer;
mod compositing;
mod decoration;
mod formats;
mod ignored;
mod late_events;
mod outputs;
mod seating;
mod shell;
mod subcompositing;
mod surface_data;

use std::fs::remove_file;
use std::io::Error as InputOutputError;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::thread::spawn;
use std::time::Duration;

use bon::Builder;
use openlde_end_to_end_testing::process_runtime_directory;
use wayland_protocols::xdg::decoration::zv1::server::zxdg_decoration_manager_v1::ZxdgDecorationManagerV1;
use wayland_protocols::xdg::shell::server::xdg_wm_base::XdgWmBase;
use wayland_protocols::xdg::xdg_output::zv1::server::zxdg_output_manager_v1::{
    Request as ManagerRequest, ZxdgOutputManagerV1,
};
use wayland_protocols::xdg::xdg_output::zv1::server::zxdg_output_v1::ZxdgOutputV1;
use wayland_server::protocol::wl_callback::WlCallback;
use wayland_server::protocol::wl_compositor::WlCompositor;
use wayland_server::protocol::wl_output::WlOutput;
use wayland_server::protocol::wl_seat::WlSeat;
use wayland_server::protocol::wl_shm::WlShm;
use wayland_server::protocol::wl_subcompositor::WlSubcompositor;
use wayland_server::{Client, DataInit, Dispatch, Display, DisplayHandle};

pub use self::committed_buffer::CommittedBuffer;
use self::compositing::Compositing;
use self::decoration::Decorations;
use self::formats::Formats;
use self::ignored::Ignored;
use self::late_events::LateEvents;
use self::outputs::Outputs;
use self::seating::Seating;
use self::shell::Shell;
use self::subcompositing::Subcompositing;

const POLL_INTERVAL: Duration = Duration::from_millis(1);
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);
const COMMIT_BACKLOG: usize = 16;

#[derive(Builder)]
struct ServerState {
    listener: UnixListener,
    commits: SyncSender<CommittedBuffer>,
    late_events: LateEvents,
    frame_callbacks: Vec<WlCallback>,
}

impl ServerState {
    fn record(&self, committed: CommittedBuffer) {
        let _delivered = self.commits.try_send(committed);
    }
}

impl Dispatch<ZxdgOutputManagerV1, ()> for ServerState {
    fn request(
        state: &mut Self,
        _client: &Client,
        _resource: &ZxdgOutputManagerV1,
        request: ManagerRequest,
        _data: &(),
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let ManagerRequest::GetXdgOutput { id, output } = request {
            let _logical: ZxdgOutputV1 = data_initializer.init(id, Ignored);
            state.late_events.outputs.push(output);
        }
    }
}

pub(crate) enum Instruction {
    ConnectSecondOutput(SyncSender<()>),
    StopAnswering(SyncSender<()>),
    Send(fn(&LateEvents), SyncSender<()>),
}

#[derive(Builder)]
pub struct FakeCompositor {
    socket_path: PathBuf,
    instructions: Sender<Instruction>,
    commits: Receiver<CommittedBuffer>,
}

impl FakeCompositor {
    pub fn start(name: &str) -> Result<Self, InputOutputError> {
        let directory = process_runtime_directory(Path::new(env!("CARGO_TARGET_TMPDIR")), "fake")?;
        let socket_path = directory.join(name);
        let _absent = remove_file(&socket_path);
        let listener = UnixListener::bind(&socket_path)?;
        listener.set_nonblocking(true)?;
        let display = Display::<ServerState>::new().map_err(InputOutputError::other)?;
        create_globals(&display.handle());
        let (instructions, requests) = channel();
        let (committed, commits) = sync_channel(COMMIT_BACKLOG);
        let state = ServerState::builder()
            .listener(listener)
            .commits(committed)
            .late_events(LateEvents::builder().build())
            .frame_callbacks(Vec::new())
            .build();
        spawn(move || serve(display, state, &requests));
        Ok(Self::builder()
            .socket_path(socket_path)
            .instructions(instructions)
            .commits(commits)
            .build())
    }

    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    pub fn next_committed_buffer(&self) -> Result<CommittedBuffer, InputOutputError> {
        self.commits
            .recv_timeout(REPLY_TIMEOUT)
            .map_err(InputOutputError::other)
    }

    pub fn connect_second_output(&self) -> Result<(), InputOutputError> {
        self.perform(Instruction::ConnectSecondOutput)
    }

    pub fn stop_answering(&self) -> Result<(), InputOutputError> {
        self.perform(Instruction::StopAnswering)
    }

    pub fn send_window_events(&self) -> Result<(), InputOutputError> {
        self.perform(|done| Instruction::Send(LateEvents::send_window_events, done))
    }

    pub fn release_buffers(&self) -> Result<(), InputOutputError> {
        self.perform(|done| Instruction::Send(LateEvents::release_buffers, done))
    }

    pub fn point_at_subsurfaces(&self) -> Result<(), InputOutputError> {
        self.perform(|done| Instruction::Send(LateEvents::point_at_subsurfaces, done))
    }

    pub fn update_outputs(&self) -> Result<(), InputOutputError> {
        self.perform(|done| Instruction::Send(LateEvents::update_outputs, done))
    }

    fn perform(
        &self,
        instruction: impl FnOnce(SyncSender<()>) -> Instruction,
    ) -> Result<(), InputOutputError> {
        let (done, reply) = sync_channel(1);
        self.instructions
            .send(instruction(done))
            .map_err(InputOutputError::other)?;
        reply
            .recv_timeout(REPLY_TIMEOUT)
            .map_err(InputOutputError::other)
    }
}

fn create_globals(handle: &DisplayHandle) {
    handle.create_global::<ServerState, WlCompositor, _>(6, Compositing);
    handle.create_global::<ServerState, WlSubcompositor, _>(1, Subcompositing);
    handle.create_global::<ServerState, WlShm, _>(1, Formats);
    handle.create_global::<ServerState, XdgWmBase, _>(1, Shell);
    handle.create_global::<ServerState, ZxdgDecorationManagerV1, _>(1, Decorations);
    handle.create_global::<ServerState, ZxdgOutputManagerV1, _>(3, ());
    handle.create_global::<ServerState, WlOutput, _>(4, Outputs);
    handle.create_global::<ServerState, WlSeat, _>(5, Seating);
}

fn serve(
    mut display: Display<ServerState>,
    mut state: ServerState,
    requests: &Receiver<Instruction>,
) {
    loop {
        let instruction = requests.recv_timeout(POLL_INTERVAL);
        if matches!(instruction, Err(RecvTimeoutError::Disconnected)) {
            return;
        }
        accept_and_dispatch(&mut display, &mut state);
        match instruction {
            Ok(Instruction::ConnectSecondOutput(done)) => add_output(&mut display, &done),
            Ok(Instruction::StopAnswering(done)) => return stay_silent(requests, &done),
            Ok(Instruction::Send(send, done)) => {
                send(&state.late_events);
                flush_and_reply(&mut display, &done);
            }
            Err(_) => {}
        }
    }
}

fn add_output(display: &mut Display<ServerState>, done: &SyncSender<()>) {
    display
        .handle()
        .create_global::<ServerState, WlOutput, _>(4, Outputs);
    flush_and_reply(display, done);
}

fn flush_and_reply(display: &mut Display<ServerState>, done: &SyncSender<()>) {
    let _flushed = display.flush_clients();
    let _delivered = done.send(());
}

fn stay_silent(requests: &Receiver<Instruction>, done: &SyncSender<()>) {
    let _delivered = done.send(());
    requests.iter().for_each(drop);
}

fn accept_and_dispatch(display: &mut Display<ServerState>, state: &mut ServerState) {
    if let Ok((stream, _address)) = state.listener.accept() {
        let _client = display.handle().insert_client(stream, Arc::new(()));
    }
    let _dispatched = display.dispatch_clients(state);
    state
        .frame_callbacks
        .drain(..)
        .for_each(|callback| callback.done(0));
    let _flushed = display.flush_clients();
}
