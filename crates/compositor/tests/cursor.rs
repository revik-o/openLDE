#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared cursor helpers"
)]
mod cursor_support;
mod temporary_compositor;

use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{CapturedFrame, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, CursorShape, OPEN_WINDOW_DEADLINE, TestClient, TestClientError, TestWindow,
    WindowRequest,
};

use cursor_support::{
    ARROW_COLOUR, BACKGROUND_COLOUR, OUTPUT_HEIGHT, OUTPUT_WIDTH, has_announced_theme_directory,
    is_inside_fixture_theme, start_cursor_compositor, theme_directory_of_another_process,
};

const POINTER_X: u32 = 300;
const POINTER_Y: u32 = 200;
const CURSOR_REACH: u32 = 16;
const WINDOW_COLOUR: [u8; 4] = [90, 60, 30, 255];
const FRAME_DEADLINE: Duration = Duration::from_secs(1);
const FRAME_INTERVAL: Duration = Duration::from_millis(16);

#[derive(Builder)]
struct PointedWindow {
    client: TestClient,
    window: TestWindow,
    pointer: (u32, u32),
}

fn move_pointer(running: &RunningCompositor, x: u32, y: u32) -> Result<(), CompositorError> {
    running.move_pointer_to(f64::from(x), f64::from(y))
}

fn is_near_pointer(x: u32, y: u32) -> bool {
    x.abs_diff(POINTER_X) < CURSOR_REACH && y.abs_diff(POINTER_Y) < CURSOR_REACH
}

fn first_cursor_pixel_away_from_pointer(frame: &CapturedFrame) -> Option<(u32, u32)> {
    (0..OUTPUT_HEIGHT)
        .flat_map(|y| (0..OUTPUT_WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| !is_near_pointer(x, y))
        .find(|&(x, y)| frame.pixel_at(x, y) != Some(BACKGROUND_COLOUR))
}

fn open_window_under_pointer(
    running: &RunningCompositor,
) -> Result<PointedWindow, TestClientError> {
    let mut client = TestClient::connect(running.socket_path())?;
    let [red, green, blue, _] = WINDOW_COLOUR;
    let request = WindowRequest::builder()
        .title("Pointed")
        .application_identifier("org.openlde.Cursor")
        .width(200)
        .height(100)
        .colour(Colour::opaque(red, green, blue))
        .build();
    let window = client.open_window(&request)?;
    let geometry = running
        .window_list_snapshot()
        .ok()
        .and_then(|records| records.first().map(|record| record.identifier))
        .and_then(|identifier| running.window_geometry(identifier).ok().flatten())
        .ok_or(TestClientError::InvalidDimensions)?;
    let inside = u32::try_from(geometry.x + 20)
        .ok()
        .zip(u32::try_from(geometry.y + 20).ok())
        .ok_or(TestClientError::InvalidDimensions)?;
    Ok(PointedWindow::builder()
        .client(client)
        .window(window)
        .pointer(inside)
        .build())
}

fn wait_for_pointer_enter(
    client: &mut TestClient,
    window: &TestWindow,
) -> Result<(), TestClientError> {
    let started = Instant::now();
    while window.pointer_events().is_empty() && started.elapsed() < OPEN_WINDOW_DEADLINE {
        client.dispatch_pending()?;
        sleep(Duration::from_millis(5));
    }
    Ok(())
}

fn hover_window(running: &RunningCompositor) -> Result<PointedWindow, TestClientError> {
    let mut mapped = open_window_under_pointer(running)?;
    let (x, y) = mapped.pointer;
    move_pointer(running, x, y).map_err(|_| TestClientError::InvalidDimensions)?;
    wait_for_pointer_enter(&mut mapped.client, &mapped.window)?;
    Ok(mapped)
}

fn pixel_under_pointer(running: &RunningCompositor, (x, y): (u32, u32)) -> Option<[u8; 4]> {
    running.render_frame().ok()?.pixel_at(x, y)
}

#[test]
fn default_cursor_is_drawn_on_the_output() {
    if !is_inside_fixture_theme("default_cursor_is_drawn_on_the_output") {
        return;
    }
    let running = start_cursor_compositor("cursor-default").expect("start headless compositor");

    move_pointer(&running, POINTER_X, POINTER_Y).expect("move the pointer over the background");
    let frame = running.render_frame().expect("render a frame");

    assert_ne!(
        frame.pixel_at(POINTER_X, POINTER_Y),
        Some(BACKGROUND_COLOUR),
        "the default cursor must be drawn at the pointer position ({POINTER_X}, {POINTER_Y})"
    );
    assert_eq!(
        first_cursor_pixel_away_from_pointer(&frame),
        None,
        "only the pointer position may differ from the background colour"
    );
}

#[test]
fn themed_cursor_keeps_its_colours() {
    if !is_inside_fixture_theme("themed_cursor_keeps_its_colours") {
        return;
    }
    let running = start_cursor_compositor("cursor-colours").expect("start headless compositor");

    move_pointer(&running, POINTER_X, POINTER_Y).expect("move the pointer over the background");
    let hot_spot = pixel_under_pointer(&running, (POINTER_X, POINTER_Y));

    assert_eq!(
        hot_spot,
        Some(ARROW_COLOUR),
        "the fixture theme's pure red arrow must be drawn red at the pointer hot spot"
    );
}

#[test]
fn cursor_shape_request_changes_the_cursor() {
    if !is_inside_fixture_theme("cursor_shape_request_changes_the_cursor") {
        return;
    }
    let running = start_cursor_compositor("cursor-shape").expect("start headless compositor");
    let mut mapped = hover_window(&running).expect("hover a window");
    let probe = mapped.pointer;

    let arrow = pixel_under_pointer(&running, probe);
    let shape_request = mapped.client.set_cursor_shape(CursorShape::Text);
    let beam = pixel_under_pointer(&running, probe);
    let hide_request = mapped.client.hide_cursor();
    let hidden = pixel_under_pointer(&running, probe);

    assert!(
        shape_request.is_ok() && hide_request.is_ok(),
        "the compositor must accept cursor requests: {shape_request:?}, {hide_request:?}"
    );
    assert_ne!(
        arrow,
        Some(WINDOW_COLOUR),
        "the default arrow must be drawn over the window before the client asks for a shape"
    );
    assert_ne!(
        beam, arrow,
        "the text shape must change the cursor image at the pointer"
    );
    assert_ne!(
        beam,
        Some(WINDOW_COLOUR),
        "the text cursor must be drawn over the window"
    );
    assert_eq!(
        hidden,
        Some(WINDOW_COLOUR),
        "set_cursor with a null surface must hide the cursor"
    );
}

fn render_until_cursor_frame_arrives(
    running: &RunningCompositor,
    client: &mut TestClient,
) -> Result<(), TestClientError> {
    let deadline = Instant::now() + FRAME_DEADLINE;
    while !client.cursor_frame_callback_done() && Instant::now() < deadline {
        running
            .render_frame()
            .map_err(|_| TestClientError::InvalidDimensions)?;
        client.global_interfaces()?;
        client.dispatch_pending()?;
        sleep(FRAME_INTERVAL);
    }
    Ok(())
}

#[test]
fn client_cursor_surface_gets_frame_callbacks() {
    if !is_inside_fixture_theme("client_cursor_surface_gets_frame_callbacks") {
        return;
    }
    let running = start_cursor_compositor("cursor-frame").expect("start headless compositor");
    let mut mapped = hover_window(&running).expect("hover a window");

    let request = mapped.client.set_cursor_surface();
    let done_before_render = mapped.client.cursor_frame_callback_done();
    let rendered = render_until_cursor_frame_arrives(&running, &mut mapped.client);

    assert!(
        request.is_ok() && rendered.is_ok(),
        "the cursor surface must be accepted and frames rendered: {request:?}, {rendered:?}"
    );
    assert!(
        !done_before_render,
        "the cursor surface frame callback fired before any frame was rendered"
    );
    assert!(
        mapped.client.cursor_frame_callback_done(),
        "the client's cursor surface received no frame callback within one second of render_frame calls"
    );
}

#[test]
fn destroyed_cursor_surface_shows_the_default_arrow() {
    if !is_inside_fixture_theme("destroyed_cursor_surface_shows_the_default_arrow") {
        return;
    }
    let running = start_cursor_compositor("cursor-destroyed").expect("start headless compositor");
    let mut mapped = hover_window(&running).expect("hover a window");
    let probe = mapped.pointer;

    let arrow = pixel_under_pointer(&running, probe);
    let set_request = mapped.client.set_cursor_surface();
    let client_cursor = pixel_under_pointer(&running, probe);
    let destroy_request = mapped.client.destroy_cursor_surface();
    let after_destruction = pixel_under_pointer(&running, probe);

    assert!(
        set_request.is_ok() && destroy_request.is_ok(),
        "the compositor must accept the cursor surface and its destruction: {set_request:?}, {destroy_request:?}"
    );
    assert_ne!(
        arrow,
        Some(WINDOW_COLOUR),
        "the default arrow must be drawn over the window before the client sets a surface"
    );
    assert_ne!(
        client_cursor, arrow,
        "the client's cursor surface must be drawn before it is destroyed"
    );
    assert_eq!(
        after_destruction, arrow,
        "the default arrow must be drawn at the pointer once the cursor surface is destroyed"
    );
}

#[test]
fn two_processes_of_the_cursor_tests_use_different_theme_directories() {
    let test_name = "two_processes_of_the_cursor_tests_use_different_theme_directories";
    if has_announced_theme_directory(test_name) {
        return;
    }

    let first = theme_directory_of_another_process(test_name).unwrap();
    let second = theme_directory_of_another_process(test_name).unwrap();

    assert!(
        first.is_some() && second.is_some(),
        "both processes must report their theme directory, got {first:?} and {second:?}"
    );
    assert_ne!(
        first, second,
        "two processes of the cursor tests must not share a theme directory"
    );
}
