mod decorations_support;
mod support;

use bon::Builder;
use openlde_compositor::{
    CapturedFrame, DecorationMode as CompositorMode, RunningCompositor, ToplevelSnapshot,
};
use openlde_end_to_end_testing::{
    Colour, DecorationMode as ClientMode, DecorationPreference, TestClient, WindowRequest,
};
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

use decorations_support::{area_pixels, pixels_where, whole_frame_pixels};
use support::start_compositor;

const WINDOW_WIDTH: i32 = 200;
const WINDOW_HEIGHT: i32 = 120;
const RESIZED_WIDTH: i32 = 320;
const RESIZED_HEIGHT: i32 = 160;
const TITLE_BAR_HEIGHT: i32 = 28;
const BACKGROUND_COLOUR: [u8; 4] = [0, 0, 0, 255];
const CONTENT_COLOUR: [u8; 4] = [32, 96, 160, 255];
const SCHEMES: [ColourScheme; 2] = [ColourScheme::Light, ColourScheme::Dark];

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

fn content_geometry(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    let identifier = running
        .window_list_snapshot()
        .ok()?
        .into_iter()
        .find_map(|record| (record.title == title).then_some(record.identifier))?;
    running.window_geometry(identifier).ok().flatten()
}

fn frame_of(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    running.window_frame(title).ok()?
}

fn title_bar_colours() -> Vec<[u8; 4]> {
    SCHEMES
        .into_iter()
        .map(|scheme| TitleBarTokens::for_scheme(scheme).background())
        .map(|colour| [colour.red(), colour.green(), colour.blue(), colour.alpha()])
        .collect()
}

fn band_pixels(content: Rectangle, left: i32, width: i32) -> Vec<(u32, u32)> {
    area_pixels((
        left,
        content.y - TITLE_BAR_HEIGHT,
        width.cast_unsigned(),
        TITLE_BAR_HEIGHT.cast_unsigned(),
    ))
}

#[derive(Builder)]
struct Observed {
    content: Rectangle,
    frame: Option<Rectangle>,
    capture: CapturedFrame,
}

fn observe_window(name: &str, title: &str, preference: DecorationPreference) -> Option<Observed> {
    let running = start_compositor(name).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let _window = client
        .open_window(&window_request(title, preference))
        .ok()?;
    Some(
        Observed::builder()
            .content(content_geometry(&running, title)?)
            .maybe_frame(frame_of(&running, title))
            .capture(running.render_frame().ok()?)
            .build(),
    )
}

fn expected_frame(content: Rectangle, bar_height: i32) -> Rectangle {
    Rectangle::builder()
        .x(content.x)
        .y(content.y - bar_height)
        .width(WINDOW_WIDTH)
        .height(WINDOW_HEIGHT + bar_height)
        .build()
}

fn layout_for(window_width: i32) -> TitleBarLayout {
    TitleBarLayout::builder()
        .window_width(window_width.cast_unsigned())
        .tokens(TitleBarTokens::for_scheme(ColourScheme::Light))
        .build()
}

fn close_button_pixels(layout: &TitleBarLayout, content: Rectangle) -> Vec<(u32, u32)> {
    layout
        .button_bounds(TitleBarPart::Close)
        .map(|(left, top, width, height)| {
            let top = top + content.y - TITLE_BAR_HEIGHT;
            (left + content.x, top, width, height)
        })
        .map(area_pixels)
        .unwrap_or_default()
}

fn title_bar_findings(observed: &Observed) -> (bool, bool, bool) {
    let content = observed.content;
    let bar_colours = title_bar_colours();
    let plain = |colour: [u8; 4]| bar_colours.contains(&colour);
    let drawn = |colour: [u8; 4]| !plain(colour) && colour != BACKGROUND_COLOUR;
    let layout = layout_for(WINDOW_WIDTH);
    let close = close_button_pixels(&layout, content);
    let (_, _, title_width, _) = layout.title_bounds();
    let title = band_pixels(content, content.x, title_width.cast_signed());
    let band = band_pixels(content, content.x, WINDOW_WIDTH);
    let capture = &observed.capture;
    (
        pixels_where(capture, &band, plain) > band.len() / 2,
        pixels_where(capture, &close, drawn) > 0,
        pixels_where(capture, &title, drawn) > 0,
    )
}

fn assert_without_title_bar(observed: &Observed, preference: DecorationPreference) {
    let bar_colours = title_bar_colours();
    let title_bar_pixels = pixels_where(
        &observed.capture,
        &whole_frame_pixels(&observed.capture),
        |colour| bar_colours.contains(&colour),
    );
    assert_eq!(
        (observed.frame, title_bar_pixels),
        (Some(expected_frame(observed.content, 0)), 0),
        "a window at {:?} in {preference:?} mode must have its frame equal to its content and no pixel of the surface/titlebar colour",
        observed.content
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
    let colours = title_bar_colours();
    let added = band_pixels(
        content,
        content.x + WINDOW_WIDTH,
        RESIZED_WIDTH - WINDOW_WIDTH,
    );
    let close = close_button_pixels(&layout_for(RESIZED_WIDTH), content);
    let drawn = |colour: [u8; 4]| !colours.contains(&colour) && colour != BACKGROUND_COLOUR;
    let expected = Rectangle::builder()
        .x(before.x)
        .y(before.y)
        .width(RESIZED_WIDTH)
        .height(RESIZED_HEIGHT + TITLE_BAR_HEIGHT)
        .build();
    assert_eq!(
        (
            frame_of(&running, "Growing"),
            pixels_where(&capture, &added, |colour| colours.contains(&colour)) > 0,
            pixels_where(&capture, &close, drawn) > 0,
        ),
        (Some(expected), true, true),
        "a server-side window framed at {before:?} that commits {RESIZED_WIDTH}x{RESIZED_HEIGHT} must keep its frame origin, have a frame of the new width with the {TITLE_BAR_HEIGHT} px bar on top, the surface/titlebar colour above the added width and its close button drawn at the new right edge"
    );
}
