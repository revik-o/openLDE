mod support;

use openlde_compositor::{DecorationMode as CompositorMode, ToplevelSnapshot};
use openlde_end_to_end_testing::{
    Colour, DecorationMode as ClientMode, DecorationPreference, TestClient, WindowRequest,
};

use support::start_compositor;

fn window_request(title: &str, preference: DecorationPreference) -> WindowRequest {
    WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Decorations")
        .width(200)
        .height(120)
        .colour(Colour::opaque(32, 96, 160))
        .decoration(preference)
        .build()
}

fn recorded_mode(snapshots: &[ToplevelSnapshot], title: &str) -> Option<CompositorMode> {
    snapshots
        .iter()
        .find(|snapshot| snapshot.title() == title)
        .map(ToplevelSnapshot::decoration_mode)
}

#[test]
fn server_side_mode_is_negotiated() {
    let running = start_compositor("decorations_server_side").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");

    let asking = client
        .open_window(&window_request("Asking", DecorationPreference::ServerSide))
        .expect("open the window that asks for server-side mode");
    let indifferent = client
        .open_window(&window_request(
            "Indifferent",
            DecorationPreference::NoPreference,
        ))
        .expect("open the window without a preference");
    let snapshots = running.toplevel_snapshots().expect("read snapshots");

    assert_eq!(
        (
            asking.configured_decoration_mode(),
            indifferent.configured_decoration_mode(),
            recorded_mode(&snapshots, "Asking"),
            recorded_mode(&snapshots, "Indifferent"),
        ),
        (
            Some(ClientMode::ServerSide),
            Some(ClientMode::ServerSide),
            Some(CompositorMode::ServerSide),
            Some(CompositorMode::ServerSide),
        ),
        "a client that asks for server-side mode and one without a preference must both be configured server-side and recorded as such"
    );
}

#[test]
fn client_side_request_is_honoured() {
    let running = start_compositor("decorations_client_side").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");

    let drawing = client
        .open_window(&window_request("Drawing", DecorationPreference::ClientSide))
        .expect("open the window that asks for client-side mode");
    let snapshots = running.toplevel_snapshots().expect("read snapshots");

    assert_eq!(
        (
            drawing.configured_decoration_mode(),
            recorded_mode(&snapshots, "Drawing"),
        ),
        (
            Some(ClientMode::ClientSide),
            Some(CompositorMode::ClientSide)
        ),
        "a client that asks for client-side mode must be configured client-side and recorded as such"
    );
}
