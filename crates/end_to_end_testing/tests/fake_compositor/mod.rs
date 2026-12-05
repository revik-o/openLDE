#![expect(
    dead_code,
    reason = "each test binary uses only a part of the shared fake compositor"
)]

mod announce;
mod buffer_data;
mod committed_buffer;
mod compositing;
mod formats;
mod ignored;
mod shell;
mod surface_data;

use std::fs::{create_dir_all, remove_file};
use std::io::Error as InputOutputError;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::thread::spawn;
use std::time::Duration;

use bon::Builder;
use wayland_protocols::xdg::shell::server::xdg_wm_base::XdgWmBase;
use wayland_protocols::xdg::xdg_output::zv1::server::zxdg_output_manager_v1::{
    Request as ManagerRequest, ZxdgOutputManagerV1,
};
use wayland_protocols::xdg::xdg_output::zv1::server::zxdg_output_v1::ZxdgOutputV1;
use wayland_server::protocol::wl_compositor::WlCompositor;
use wayland_server::protocol::wl_output::WlOutput;
use wayland_server::protocol::wl_shm::WlShm;
use wayland_server::protocol::wl_subcompositor::WlSubcompositor;
use wayland_server::{Client, DataInit, Dispatch, Display, DisplayHandle};

pub use self::committed_buffer::CommittedBuffer;
use self::compositing::Compositing;
use self::formats::Formats;
use self::ignored::Ignored;
use self::shell::Shell;

const POLL_INTERVAL: Duration = Duration::from_millis(1);
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);

struct ServerState {
    listener: UnixListener,
    commits: Sender<CommittedBuffer>,
}

impl ServerState {
    fn record(&self, committed: CommittedBuffer) {
        let _delivered = self.commits.send(committed);
    }
}

impl Dispatch<ZxdgOutputManagerV1, ()> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &ZxdgOutputManagerV1,
        request: ManagerRequest,
        _data: &(),
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let ManagerRequest::GetXdgOutput { id, .. } = request {
            let _logical: ZxdgOutputV1 = data_initializer.init(id, Ignored);
        }
    }
}

#[derive(Builder)]
pub struct FakeCompositor {
    socket_path: PathBuf,
    hotplugs: Sender<SyncSender<()>>,
    commits: Receiver<CommittedBuffer>,
}

impl FakeCompositor {
    pub fn start(name: &str) -> Result<Self, InputOutputError> {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR"));
        create_dir_all(directory)?;
        let socket_path = directory.join(name);
        let _absent = remove_file(&socket_path);
        let listener = UnixListener::bind(&socket_path)?;
        listener.set_nonblocking(true)?;
        let display = Display::<ServerState>::new().map_err(InputOutputError::other)?;
        create_globals(&display.handle());
        let (hotplugs, requests) = channel();
        let (committed, commits) = channel();
        let state = ServerState {
            listener,
            commits: committed,
        };
        spawn(move || serve(display, state, &requests));
        Ok(Self::builder()
            .socket_path(socket_path)
            .hotplugs(hotplugs)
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
        let (done, reply) = sync_channel(1);
        self.hotplugs.send(done).map_err(InputOutputError::other)?;
        reply
            .recv_timeout(REPLY_TIMEOUT)
            .map_err(InputOutputError::other)
    }
}

fn create_globals(handle: &DisplayHandle) {
    handle.create_global::<ServerState, WlCompositor, _>(6, Compositing);
    handle.create_global::<ServerState, WlSubcompositor, _>(1, Ignored);
    handle.create_global::<ServerState, WlShm, _>(1, Formats);
    handle.create_global::<ServerState, XdgWmBase, _>(1, Shell);
    handle.create_global::<ServerState, ZxdgOutputManagerV1, _>(3, ());
    handle.create_global::<ServerState, WlOutput, _>(4, Ignored);
}

fn serve(
    mut display: Display<ServerState>,
    mut state: ServerState,
    requests: &Receiver<SyncSender<()>>,
) {
    loop {
        let hotplug = requests.recv_timeout(POLL_INTERVAL);
        if matches!(hotplug, Err(RecvTimeoutError::Disconnected)) {
            return;
        }
        accept_and_dispatch(&mut display, &mut state);
        if let Ok(done) = hotplug {
            display
                .handle()
                .create_global::<ServerState, WlOutput, _>(4, Ignored);
            let _flushed = display.flush_clients();
            let _delivered = done.send(());
        }
    }
}

fn accept_and_dispatch(display: &mut Display<ServerState>, state: &mut ServerState) {
    if let Ok((stream, _address)) = state.listener.accept() {
        let _client = display.handle().insert_client(stream, Arc::new(()));
    }
    let _dispatched = display.dispatch_clients(state);
    let _flushed = display.flush_clients();
}
