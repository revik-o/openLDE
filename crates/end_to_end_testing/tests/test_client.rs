mod fake_compositor;

use std::path::Path;

use openlde_end_to_end_testing::{Colour, PointerEvent, TestClient, WindowRequest};
use wayland_server::WEnum;
use wayland_server::protocol::wl_shm::Format;

use crate::fake_compositor::FakeCompositor;
use crate::fake_compositor::alive_count::alive_count;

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

#[test]
fn destroying_a_cursor_surface_that_was_never_set_names_the_surface() {
    let compositor = FakeCompositor::start("t1122-cursor").expect("start compositor");
    let mut client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let request = WindowRequest::builder()
        .title("Cursorless window")
        .application_identifier("openlde.cursorless_window")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .build();
    let _window = client.open_window(&request).expect("open window");

    let destruction = client.destroy_cursor_surface();

    let report = format!("{destruction:?}");
    let words = report.to_lowercase().replace([' ', '_'], "");
    assert!(
        destruction.is_err() && words.contains("cursorsurface") && !words.contains("wlsurface"),
        "the error must name the missing cursor surface, not a wl_surface global, got {report}"
    );
}

#[test]
fn dropped_client_with_a_pending_window_event_releases_the_window_queue() {
    let compositor = FakeCompositor::start("t1082-window").expect("start compositor");
    let mut client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let request = WindowRequest::builder()
        .title("Late event window")
        .application_identifier("openlde.late_event_window")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .build();
    client.global_interfaces().expect("list Wayland globals");
    let states_before_window = client.registry_states().len();
    let window = client.open_window(&request).expect("open window");
    let mut session = client.surface_session().expect("bind surface session");
    let states = client.registry_states();
    assert!(
        states.len() >= states_before_window + 3,
        "the test hook must observe the shell and toplevel of the window queue"
    );

    drop(client);
    compositor.send_window_events().expect("send window events");
    session
        .roundtrip()
        .expect("read the window events that follow the client");
    drop(window);
    drop(session);

    assert_eq!(
        alive_count(&states),
        0,
        "no window queue may stay alive after the client is dropped"
    );
}

#[test]
fn pointer_events_of_an_unwatched_subsurface_belong_to_its_own_window() {
    let compositor = FakeCompositor::start("t1084-subsurface").expect("start compositor");
    let mut client = TestClient::connect(compositor.socket_path()).expect("connect client");
    let request = WindowRequest::builder()
        .title("Pointed window")
        .application_identifier("openlde.pointed_window")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .build();
    let first = client.open_window(&request).expect("open the first window");
    let second = client
        .open_window(&request)
        .expect("open the second window");
    let mut session = client.surface_session().expect("bind surface session");
    let _subsurface = session.create_subsurface(&second.surface());
    session.roundtrip().expect("create the subsurface");

    compositor
        .point_at_subsurfaces()
        .expect("send a pointer enter for the subsurface");
    session.roundtrip().expect("read the pointer events");
    client.dispatch_pending().expect("dispatch pointer events");

    assert_eq!(
        (first.pointer_events(), second.pointer_events()),
        (Vec::new(), vec![PointerEvent::Enter { x: 3.0, y: 4.0 }]),
        "events of a subsurface must be logged for the window that owns it, and only there"
    );
}
