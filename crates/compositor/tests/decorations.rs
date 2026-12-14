mod activation_support;
mod buffer_support;
mod decoration_client_support;
mod decorations_support;
mod registry_support;
mod support;
mod temporary_compositor;
mod title_bar_findings_support;
mod toplevel_support;

use openlde_compositor::DecorationMode as CompositorMode;
use openlde_end_to_end_testing::{DecorationMode as ClientMode, DecorationPreference, TestClient};
use openlde_window_management::Rectangle;
use wayland_client::Proxy;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::{
    Error as DecorationError, Mode, ZxdgToplevelDecorationV1,
};

use activation_support::{
    ACTIVE_INKS, INACTIVE_INKS, LOWER, UPPER, click_title_bar, title_and_glyph_inks,
    two_windows_apart,
};
use decoration_client_support::{DecorationClient, mapped_and_mode, show_server_side_window};
use decorations_support::{recorded_mode, window_request};
use support::start_compositor;
use title_bar_findings_support::{
    TITLE_BAR_HEIGHT, assert_without_title_bar, content_geometry, expected_frame, frame_of,
    observe_window, resized_bar_findings, shown_title_bar, title_bar_findings,
};

const RESIZED_WIDTH: i32 = 320;
const RESIZED_HEIGHT: i32 = 160;
const CONTENT_COLOUR: [u8; 4] = [32, 96, 160, 255];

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

#[test]
fn decorated_window_has_title_bar_above_it() {
    let observed = observe_window("decor_bar", "Decorated", DecorationPreference::ServerSide)
        .expect("observe the server-side window");

    let content = observed.content;
    assert_eq!(
        (
            observed.frame,
            title_bar_findings(&observed),
            observed
                .capture
                .pixel_at(content.x.cast_unsigned(), content.y.cast_unsigned()),
        ),
        (
            Some(expected_frame(content, TITLE_BAR_HEIGHT)),
            (true, true, true),
            Some(CONTENT_COLOUR),
        ),
        "a server-side window at {content:?} must have its frame start {TITLE_BAR_HEIGHT} px above the content, the surface/titlebar colour across the {TITLE_BAR_HEIGHT} px band above it, drawn pixels where the close button and the title are, and its content below"
    );
}

#[test]
fn client_side_window_has_no_title_bar() {
    let preference = DecorationPreference::ClientSide;
    let observed = observe_window("decor_drawing", "Drawing", preference).expect("observe it");
    assert_without_title_bar(&observed, preference);
}

#[test]
fn window_without_decoration_negotiation_has_no_title_bar() {
    let preference = DecorationPreference::NotNegotiated;
    let observed = observe_window("decor_silent", "Silent", preference).expect("observe it");
    assert_without_title_bar(&observed, preference);
}

#[test]
fn title_bar_follows_a_window_that_resizes_itself() {
    let running = start_compositor("decor_resize").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let window = client
        .open_window(&window_request("Growing", DecorationPreference::ServerSide))
        .expect("open the server-side window");
    let before = frame_of(&running, "Growing").expect("read the frame before the resize");
    let new_size = (
        RESIZED_WIDTH.cast_unsigned(),
        RESIZED_HEIGHT.cast_unsigned(),
    );
    client
        .commit_window_size(&window, new_size)
        .expect("commit the new size");

    let content = content_geometry(&running, "Growing").expect("read the resized content");
    let capture = running.render_frame().expect("render a frame");
    let expected = Rectangle::builder()
        .x(before.x)
        .y(before.y)
        .width(RESIZED_WIDTH)
        .height(RESIZED_HEIGHT + TITLE_BAR_HEIGHT)
        .build();
    assert_eq!(
        (
            frame_of(&running, "Growing"),
            resized_bar_findings(&capture, content, RESIZED_WIDTH),
        ),
        (Some(expected), (true, true)),
        "a server-side window framed at {before:?} that commits {RESIZED_WIDTH}x{RESIZED_HEIGHT} must keep its frame origin, have a frame of the new width with the {TITLE_BAR_HEIGHT} px bar on top, the surface/titlebar colour above the added width and its close button drawn at the new right edge"
    );
}

#[test]
fn version_one_rejects_a_decoration_for_a_mapped_toplevel() {
    let running = start_compositor("decor_mapped").expect("start headless compositor");
    let mut client =
        DecorationClient::connect(running.socket_path(), "Mapped").expect("connect client");
    client.show().expect("map the window without a decoration");

    client.decorate();
    let answer = client.roundtrip();

    let error = client
        .protocol_error()
        .map(|error| (error.object_interface, error.code));
    let expected = (
        ZxdgToplevelDecorationV1::interface().name.to_owned(),
        u32::from(DecorationError::UnconfiguredBuffer),
    );
    assert_eq!(
        error,
        Some(expected),
        "a version 1 decoration for a mapped toplevel must raise unconfigured_buffer; the roundtrip answered {answer:?}"
    );
}

#[test]
fn mode_changes_at_commit_after_acknowledgement() {
    let (running, mut client) =
        show_server_side_window("decor_change").expect("show a server-side window");
    let observe = || mapped_and_mode(&running).map(|(_, mode)| mode);

    client
        .request_mode(Mode::ClientSide)
        .expect("ask for client-side mode");
    let configured = (client.configured_mode(), observe());
    client.acknowledge().expect("acknowledge the new mode");
    let acknowledged = observe();
    client.commit().expect("commit the acknowledged state");

    assert_eq!(
        (configured, acknowledged, observe()),
        (
            (Some(Mode::ClientSide), Some(CompositorMode::ServerSide)),
            Some(CompositorMode::ServerSide),
            Some(CompositorMode::ClientSide),
        ),
        "the snapshot must keep the old mode through configure and acknowledgement and change at the commit"
    );
}

#[test]
fn server_side_mode_survives_a_remap() {
    let (running, mut client) =
        show_server_side_window("decor_remap").expect("show a server-side window");

    client.unmap().expect("unmap the window");
    client.forget_configured_mode();
    client
        .show()
        .expect("map it again with the same decoration");

    assert_eq!(
        (client.configured_mode(), mapped_and_mode(&running)),
        (
            Some(Mode::ServerSide),
            Some((true, CompositorMode::ServerSide))
        ),
        "a window that keeps its decoration object must be server-side again after a remap"
    );
}

#[test]
fn destroying_the_decoration_during_unmap_shows_client_side() {
    let (running, mut client) =
        show_server_side_window("decor_destroyed").expect("show a server-side window");

    client.destroy_decoration();
    client.unmap().expect("unmap with the decoration destroyed");
    client.show().expect("map the window again");

    assert_eq!(
        mapped_and_mode(&running),
        Some((true, CompositorMode::ClientSide)),
        "a window whose decoration object was destroyed during unmap must show client-side"
    );
}

#[test]
fn title_bar_repaints_when_the_window_is_activated() {
    let (running, _client, _windows) =
        two_windows_apart("decor_activation").expect("open two windows side by side");
    let observe = || [LOWER, UPPER].map(|title| title_and_glyph_inks(&running, title));

    let second_active = observe();
    click_title_bar(&running, LOWER).expect("click the first window's title bar");
    let first_active = observe();

    assert_eq!(
        (second_active, first_active),
        (
            [Some(INACTIVE_INKS), Some(ACTIVE_INKS)],
            [Some(ACTIVE_INKS), Some(INACTIVE_INKS)]
        ),
        "[title, glyph] inks of the [first, second] bars, before and after the first window is clicked: each bar must be repainted as active or inactive when its window gains or loses activation"
    );
}

#[test]
fn mode_change_after_mapping_adds_or_removes_the_title_bar() {
    let title = "decor_switch";
    let (running, mut client) = show_server_side_window(title).expect("show a server-side window");
    let observe = || shown_title_bar(&running, title);

    client
        .request_mode(Mode::ClientSide)
        .expect("ask for client-side mode");
    client.acknowledge().expect("acknowledge client-side mode");
    let uncommitted = observe();
    client.commit().expect("commit client-side mode");
    let client_side = observe();
    client.unset_mode().expect("unset the mode");
    client.acknowledge().expect("acknowledge the default mode");
    client.commit().expect("commit the default mode");
    let unset = observe();
    client.destroy_decoration();
    client.commit().expect("commit without the decoration");

    let with_bar = Some((TITLE_BAR_HEIGHT, true));
    let without_bar = Some((0, false));
    assert_eq!(
        [uncommitted, client_side, unset, observe()],
        [with_bar, without_bar, with_bar, without_bar],
        "(frame height above the content, title bar drawn) before the client-side commit, after it, after unset_mode and after destroying the decoration"
    );
}
