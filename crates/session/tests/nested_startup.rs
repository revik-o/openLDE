mod runtime_directory_support;

use std::error::Error;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use openlde_compositor::{Compositor, CompositorError, RunningCompositor, ToplevelSnapshot};
use openlde_end_to_end_testing::{TestClient, TestClientError, wait_for_exit};
use runtime_directory_support::temporary_runtime_directory;
use rustix::process::{Pid, Signal, kill_process};

const HOST_SOCKET: &str = "host";
const NESTED_SOCKET: &str = "openlde-nested-test";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);
const MAPPING_TIMEOUT: Duration = Duration::from_secs(5);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);

type ServedClient = Result<(TestClient, Vec<String>), TestClientError>;

struct NestedSession {
    process: Child,
}

impl NestedSession {
    fn start(runtime_directory: &Path) -> Result<Self, Box<dyn Error>> {
        let process = Command::new(env!("CARGO_BIN_EXE_openlde"))
            .args(["--nested", "--socket", NESTED_SOCKET])
            .env("XDG_RUNTIME_DIR", runtime_directory)
            .env("XDG_STATE_HOME", runtime_directory.join("state"))
            .env("WAYLAND_DISPLAY", HOST_SOCKET)
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .env("MESA_SHADER_CACHE_DISABLE", "true")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DISPLAY")
            .stdout(Stdio::piped())
            .spawn()?;
        Ok(Self { process })
    }

    fn announced_socket(&mut self) -> Option<String> {
        let output = self.process.stdout.take()?;
        announcements(output).recv_timeout(STARTUP_TIMEOUT).ok()
    }

    fn terminate(&mut self) -> Result<Option<ExitStatus>, Box<dyn Error>> {
        kill_process(Pid::from_child(&self.process), Signal::TERM)?;
        Ok(wait_for_exit(&mut self.process, SHUTDOWN_TIMEOUT)?)
    }
}

impl Drop for NestedSession {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn poll_until<Value, Failure>(
    timeout: Duration,
    mut probe: impl FnMut() -> Result<Option<Value>, Failure>,
) -> Result<Option<Value>, Failure> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if let Some(value) = probe()? {
            return Ok(Some(value));
        }
        sleep(Duration::from_millis(10));
    }
    Ok(None)
}

fn start_host(runtime_directory: &Path) -> Result<RunningCompositor, CompositorError> {
    Compositor::builder()
        .runtime_directory(runtime_directory.to_path_buf())
        .socket_name(HOST_SOCKET)
        .build()
        .start_headless()
}

fn announcements(output: ChildStdout) -> Receiver<String> {
    let (sender, receiver) = channel();
    spawn(move || {
        BufReader::new(output)
            .lines()
            .map_while(Result::ok)
            .filter_map(|line| line.strip_prefix("WAYLAND_DISPLAY=").map(str::to_owned))
            .for_each(|socket| {
                let _ = sender.send(socket);
            });
    });
    receiver
}

fn connect_client(socket_path: PathBuf) -> Option<ServedClient> {
    let (sender, receiver) = channel();
    spawn(move || {
        let served = TestClient::connect(&socket_path).and_then(|client| {
            let interfaces = client.global_interfaces()?;
            Ok((client, interfaces))
        });
        let _ = sender.send(served);
    });
    receiver.recv_timeout(CLIENT_TIMEOUT).ok()
}

#[test]
fn nested_session_serves_a_client_and_exits_cleanly_on_sigterm() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let host = start_host(runtime_directory.path()).unwrap();
    let mut session = NestedSession::start(runtime_directory.path()).unwrap();

    let announced = session
        .announced_socket()
        .map(|socket| runtime_directory.path().join(socket));
    let expected = runtime_directory.path().join(NESTED_SOCKET);
    assert_eq!(
        announced,
        Some(expected.clone()),
        "openlde --nested must print WAYLAND_DISPLAY=<socket> on stdout"
    );

    let served = connect_client(expected);
    let (_client, interfaces) = served
        .expect("the printed socket must answer a client")
        .expect("a test client must connect to the printed socket");
    assert!(
        interfaces.iter().any(|name| name == "xdg_wm_base"),
        "the nested compositor must offer xdg_wm_base, got {interfaces:?}"
    );

    let status = session.terminate().unwrap();
    assert_eq!(
        status.and_then(|status| status.code()),
        Some(0),
        "openlde --nested must exit with code 0 within 2 s of SIGTERM, got {status:?}"
    );
    host.stop().unwrap();
}

#[test]
fn nested_window_is_mapped_on_the_host() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let host = start_host(runtime_directory.path()).unwrap();
    let mut session = NestedSession::start(runtime_directory.path()).unwrap();
    assert_eq!(
        session.announced_socket().as_deref(),
        Some(NESTED_SOCKET),
        "openlde --nested must print WAYLAND_DISPLAY=<socket> on stdout"
    );

    let mapped = poll_until(MAPPING_TIMEOUT, || {
        host.toplevel_snapshots()
            .map(|toplevels| toplevels.into_iter().find(ToplevelSnapshot::is_mapped))
    })
    .unwrap();

    assert!(
        mapped.is_some(),
        "the host must list a mapped toplevel after openlde --nested prints its socket, got {:?}",
        host.toplevel_snapshots()
    );
    drop(session);
    host.stop().unwrap();
}
