mod fake_compositor;

use std::fmt::Debug;

use openlde_end_to_end_testing::{
    Colour, DecorationMode, DecorationPreference, TestClient, WindowRequest,
};

use crate::fake_compositor::FakeCompositor;

fn window_request(preference: DecorationPreference) -> WindowRequest {
    WindowRequest::builder()
        .title("Decorated")
        .application_identifier("openlde.decorated")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .decoration(preference)
        .build()
}

fn describe(error: impl Debug) -> String {
    format!("{error:?}")
}

fn configured_mode(
    name: &str,
    preference: DecorationPreference,
) -> Result<Option<DecorationMode>, String> {
    let compositor = FakeCompositor::start(name).map_err(describe)?;
    let mut client = TestClient::connect(compositor.socket_path()).map_err(describe)?;
    let window = client
        .open_window(&window_request(preference))
        .map_err(describe)?;
    Ok(window.configured_decoration_mode())
}

#[test]
fn window_request_does_not_negotiate_decorations_by_default() {
    let request = WindowRequest::builder()
        .title("Plain")
        .application_identifier("openlde.plain")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .build();

    assert_eq!(
        request.decoration(),
        DecorationPreference::NotNegotiated,
        "a window request without a decoration preference must not negotiate decorations"
    );
}

#[test]
fn window_reports_the_mode_the_compositor_configured_last() {
    let modes = [
        configured_mode("decoration-server-side", DecorationPreference::ServerSide)
            .expect("ask for server-side mode"),
        configured_mode("decoration-client-side", DecorationPreference::ClientSide)
            .expect("ask for client-side mode"),
        configured_mode(
            "decoration-no-preference",
            DecorationPreference::NoPreference,
        )
        .expect("ask for no mode"),
    ];

    assert_eq!(
        modes,
        [
            Some(DecorationMode::ServerSide),
            Some(DecorationMode::ClientSide),
            Some(DecorationMode::ServerSide),
        ],
        "the window must report the last decoration mode configured for the requested preference"
    );
}

#[test]
fn window_that_never_negotiates_sees_no_mode() {
    let mode = configured_mode(
        "decoration-not-negotiated",
        DecorationPreference::NotNegotiated,
    )
    .expect("open a window that never negotiates");

    assert_eq!(
        mode, None,
        "a window that never binds xdg-decoration must have no configured mode"
    );
}
