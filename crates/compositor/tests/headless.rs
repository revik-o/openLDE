use std::os::unix::net::UnixStream;

use openlde_compositor::{Compositor, RunningCompositor};
use openlde_end_to_end_testing::{TestClient, runtime_directory};
use tempfile::TempDir;

fn start_compositor() -> Option<(RunningCompositor, TempDir)> {
    let directory = runtime_directory("openlde-headless-test-").ok()?;
    let running = Compositor::builder()
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wayland")
        .build()
        .start_headless()
        .ok()?;
    Some((running, directory))
}

#[test]
fn compositor_keeps_serving_after_a_failed_client_insertion() {
    let (running, _runtime_directory) = start_compositor().expect("start headless compositor");
    let closed_at_once =
        UnixStream::connect(running.socket_path()).expect("open a raw connection to the socket");
    drop(closed_at_once);
    let client = TestClient::connect(running.socket_path()).expect("connect the next client");
    let globals = client.global_interfaces().expect("list Wayland globals");
    assert!(
        globals.iter().any(|global| global == "wl_compositor"),
        "the next client must still see the globals"
    );
    running.stop().expect("stop compositor");
}
