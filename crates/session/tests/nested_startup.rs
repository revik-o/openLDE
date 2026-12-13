mod runtime_directory_support;

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use openlde_compositor::{Compositor, CompositorError, RunningCompositor, ToplevelSnapshot};
use openlde_end_to_end_testing::{
    EXIT_DEADLINE, NestedSession, NestedSessionError, OPEN_WINDOW_DEADLINE, TestClient,
    TestClientError,
};
use runtime_directory_support::temporary_runtime_directory;

const HOST_SOCKET: &str = "host";
const NESTED_SOCKET: &str = "openlde-nested-test";
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);

type ServedClient = Result<(TestClient, Vec<String>), TestClientError>;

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

fn start_nested_session(runtime_directory: &Path) -> Result<NestedSession, NestedSessionError> {
    NestedSession::builder()
        .binary(env!("CARGO_BIN_EXE_openlde"))
        .host_socket(runtime_directory.join(HOST_SOCKET))
        .runtime_directory(runtime_directory)
        .socket_name(NESTED_SOCKET)
        .build()
        .start()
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
    let mut session = start_nested_session(runtime_directory.path()).unwrap();

    let announced = Some(runtime_directory.path().join(session.socket_name()));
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

    let status = session.terminate().ok();
    assert_eq!(
        status.and_then(|status| status.code()),
        Some(0),
        "openlde --nested must exit with code 0 within {EXIT_DEADLINE:?} of SIGTERM, got {status:?}"
    );
    host.stop().unwrap();
}

#[test]
fn nested_window_is_mapped_on_the_host() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let host = start_host(runtime_directory.path()).unwrap();
    let session = start_nested_session(runtime_directory.path()).unwrap();
    assert_eq!(
        Some(session.socket_name()),
        Some(NESTED_SOCKET),
        "openlde --nested must print WAYLAND_DISPLAY=<socket> on stdout"
    );

    let mapped = poll_until(OPEN_WINDOW_DEADLINE, || {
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
