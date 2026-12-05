mod fake_compositor;

use std::path::Path;

use openlde_end_to_end_testing::{Colour, TestClient, WindowRequest};
use wayland_server::WEnum;
use wayland_server::protocol::wl_shm::Format;

use crate::fake_compositor::FakeCompositor;

#[test]
fn connecting_to_a_missing_socket_reports_an_error() {
    let socket_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("missing_wayland_socket");

    let connection = TestClient::connect(&socket_path);

    assert!(
        connection.is_err(),
        "connecting to a socket that does not exist must report an error"
    );
}

#[test]
fn open_window_maps_against_the_test_compositor() {
    let compositor = FakeCompositor::start("t1079-open-window").expect("start compositor");
    let mut client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let request = WindowRequest::builder()
        .title("Test window")
        .application_identifier("openlde.test_window")
        .width(64)
        .height(48)
        .colour(Colour::opaque(10, 20, 30))
        .build();

    let window = client.open_window(&request).expect("open window");

    assert_eq!(
        window.latest_configure_size(),
        Some((0, 0)),
        "the first configure must have arrived when open_window returns"
    );
    let buffer = compositor
        .next_committed_buffer()
        .expect("the compositor must have received a buffer commit");
    assert_eq!(
        buffer.size,
        (64, 48),
        "the buffer must have the requested size"
    );
    assert_eq!(
        buffer.format,
        WEnum::Value(Format::Argb8888),
        "the buffer must use the ARGB8888 format"
    );
    assert!(
        buffer.pixels == [30, 20, 10, 255].repeat(64 * 48),
        "every pixel of the buffer must have the requested colour"
    );
}
