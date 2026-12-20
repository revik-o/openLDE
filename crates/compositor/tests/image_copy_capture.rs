use std::fmt::Debug;

use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{TestClient, TestWindow};
use openlde_window_management::Rectangle;
use wayland_client::protocol::wl_shm::Format;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::FailureReason;

mod image_copy_capture_support;
#[path = "output_hotplug_support/records.rs"]
#[expect(
    dead_code,
    reason = "this test binary uses only the output records of the hotplug helpers"
)]
mod records;
mod registry_support;
mod render_windows_support;
mod screens_support;
mod support;
mod temporary_compositor;
#[expect(
    dead_code,
    unused_imports,
    reason = "this test binary uses only a part of the shared title bar helpers"
)]
mod title_bar_actions_support;

use image_copy_capture_support::{
    BACKGROUND_COLOUR, BufferShape, CaptureClient, FrameOutcome, PRIMARY_SIZE,
    PRIMARY_WINDOW_COLOUR, SECOND_SIZE, SECOND_WINDOW_COLOUR, captured_rgb, count_rgb,
    first_difference, start_second_output_scene, top_window_geometry,
};
use render_windows_support::open_coloured_window;
use support::start_compositor;
use temporary_compositor::TemporaryCompositor;

const LOWER_COLOUR: [u8; 4] = [200, 40, 60, 255];
const UPPER_COLOUR: [u8; 4] = [30, 180, 90, 255];
const CAPTURE_GLOBALS: [&str; 4] = [
    "wl_output",
    "wl_shm",
    "ext_output_image_capture_source_manager_v1",
    "ext_image_copy_capture_manager_v1",
];

type Scene = (TemporaryCompositor, TestClient, [TestWindow; 2]);

fn start_scene(name: &str) -> Result<Scene, CompositorError> {
    let running = start_compositor(name)?;
    let mut client =
        TestClient::connect(running.socket_path()).map_err(|_| CompositorError::Unavailable)?;
    let lower = open_coloured_window(&mut client, LOWER_COLOUR)
        .map_err(|_| CompositorError::Unavailable)?;
    let upper = open_coloured_window(&mut client, UPPER_COLOUR)
        .map_err(|_| CompositorError::Unavailable)?;
    Ok((running, client, [lower, upper]))
}

fn assert_capture_globals_advertised(client: &TestClient) {
    let advertised = client.global_interfaces().unwrap_or_default();
    let missing: Vec<&str> = CAPTURE_GLOBALS
        .into_iter()
        .filter(|name| !advertised.iter().any(|global| global == name))
        .collect();
    assert_eq!(
        missing,
        Vec::<&str>::new(),
        "the compositor must advertise the capture globals"
    );
}

fn assert_matches_render(running: &RunningCompositor, outcome: &FrameOutcome, format: Format) {
    assert_eq!(
        outcome.failure(),
        None,
        "a correctly sized capture must end with ready"
    );
    let rendered = running.render_frame().ok();
    assert!(rendered.is_some(), "the output must render a frame");
    assert!(
        outcome.ready_bytes().is_some(),
        "a ready frame carries the copied bytes"
    );
    let (Some(rendered), Some(bytes)) = (rendered, outcome.ready_bytes()) else {
        return;
    };
    assert_eq!(
        u32::try_from(bytes.len()).ok(),
        Some(rendered.width() * rendered.height() * 4),
        "the buffer must hold {} x {} pixels of four bytes",
        rendered.width(),
        rendered.height()
    );
    assert_eq!(
        first_difference(&rendered, bytes, format),
        None,
        "every captured pixel must equal the rendered pixel (x, y, rendered, captured)"
    );
}

#[test]
fn captured_frame_matches_rendered_output() {
    let (running, probe, _windows) = start_scene("capture-match").expect("start the scene");
    assert_capture_globals_advertised(&probe);
    let mut capture = CaptureClient::connect(running.socket_path()).expect("open a session");
    let constraints = capture.constraints().clone();
    let output_size = running
        .render_frame()
        .map(|frame| (frame.width(), frame.height()))
        .ok();
    assert_eq!(
        constraints.size, output_size,
        "the buffer size must be the output's pixel size"
    );
    let shape = constraints
        .full_shape()
        .expect("argb8888 or xrgb8888 must be offered");

    let outcome = capture.capture(shape).expect("run the capture");

    assert_matches_render(&running, &outcome, shape.format);
}

fn assert_wrong_shape_fails_then_full_capture_succeeds(
    name: &str,
    wrong: fn(BufferShape) -> BufferShape,
    message: &str,
) -> Result<(), String> {
    let describe = |error: &dyn Debug| format!("{error:?}");
    let (running, probe, _windows) = start_scene(name).map_err(|error| describe(&error))?;
    assert_capture_globals_advertised(&probe);
    let mut capture =
        CaptureClient::connect(running.socket_path()).map_err(|error| describe(&error))?;
    let shape = capture
        .constraints()
        .full_shape()
        .ok_or("argb8888 or xrgb8888 must be offered")?;

    let failed = capture
        .capture(wrong(shape))
        .map_err(|error| describe(&error))?;

    assert_eq!(
        failed.failure(),
        Some(FailureReason::BufferConstraints),
        "{message}"
    );
    assert!(
        running.render_frame().is_ok(),
        "the compositor must keep running after a failed frame"
    );
    let retry = capture.capture(shape).map_err(|error| describe(&error))?;
    assert_matches_render(&running, &retry, shape.format);
    Ok(())
}

#[test]
fn an_undersized_buffer_fails_the_frame() {
    assert_wrong_shape_fails_then_full_capture_succeeds(
        "capture-short",
        BufferShape::without_last_row,
        "a buffer one row short must fail with buffer_constraints",
    )
    .expect("run the scenario");
}

#[test]
fn an_oversized_buffer_fails_the_frame() {
    assert_wrong_shape_fails_then_full_capture_succeeds(
        "capture-long",
        BufferShape::one_row_and_column_larger,
        "a buffer one row taller and one column wider must fail with buffer_constraints",
    )
    .expect("run the scenario");
}

fn rgb([red, green, blue, _]: [u8; 4]) -> [u8; 3] {
    [red, green, blue]
}

fn second_output_point(window: Rectangle) -> Option<(u32, u32)> {
    let x = u32::try_from(window.x + window.width / 2 - PRIMARY_SIZE.0.cast_signed()).ok()?;
    let y = u32::try_from(window.y + window.height / 2).ok()?;
    Some((x, y))
}

#[test]
fn capturing_the_second_output_shows_its_own_windows() {
    let (running, probe, _windows) =
        start_second_output_scene("capture-second").expect("start the two output scene");
    assert_capture_globals_advertised(&probe);
    let window = top_window_geometry(&running).expect("read the moved window");
    let inside = second_output_point(window).expect("the window lies on the second output");
    let mut capture = CaptureClient::connect_to_output(running.socket_path(), 1)
        .expect("open a session on the second output");
    let constraints = capture.constraints().clone();
    assert_eq!(
        constraints.size,
        Some(SECOND_SIZE),
        "the buffer size must be the second output's pixel size"
    );
    let shape = constraints
        .full_shape()
        .expect("argb8888 or xrgb8888 must be offered");

    let outcome = capture.capture(shape).expect("run the capture");

    assert_eq!(outcome.failure(), None, "the capture must end with ready");
    let bytes = outcome.ready_bytes().expect("a ready frame carries bytes");
    let (width, height) = SECOND_SIZE;
    assert_eq!(
        (
            captured_rgb(bytes, (width, inside.0, inside.1)),
            count_rgb(bytes, rgb(PRIMARY_WINDOW_COLOUR)),
            captured_rgb(bytes, (width, 0, 0)),
            captured_rgb(bytes, (width, width - 1, height - 1)),
        ),
        (
            Some(rgb(SECOND_WINDOW_COLOUR)),
            0,
            Some(BACKGROUND_COLOUR),
            Some(BACKGROUND_COLOUR),
        ),
        "the capture must show the second window at {inside:?}, no pixel of the primary window, and the background in both corners"
    );
}
