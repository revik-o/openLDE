mod support;

use std::os::unix::net::UnixStream;

use openlde_end_to_end_testing::TestClient;

use support::start_compositor;

#[test]
fn compositor_keeps_serving_after_a_failed_client_insertion() {
    let running = start_compositor("failed-insertion").expect("start headless compositor");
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
