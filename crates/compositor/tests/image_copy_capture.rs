use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use openlde_end_to_end_testing::{ComparisonOutcome, OutputCapture, TestClient};

#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared cursor helpers"
)]
mod cursor_support;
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

use cursor_support::{
    ARROW_COLOUR, BACKGROUND_COLOUR as SCENE_COLOUR, CURSOR_EDGE, is_inside_fixture_theme,
    start_cursor_compositor,
};
use image_copy_capture_support::{
    BACKGROUND_COLOUR, BufferShape, CaptureClient, FrameOutcome, HEADLESS_OUTPUT, LOWER_COLOUR,
    OwnDamage, PADDING_SENTINEL, PRIMARY_WINDOW_COLOUR, SECOND_SIZE, SECOND_WINDOW_COLOUR,
    assert_capture_globals_advertised, assert_matches_render,
    assert_wrong_shape_fails_then_full_capture_succeeds, captured_pointer_pixels, captured_rgb,
    count_rgb, damage_covers, damaged_area, first_difference, grow_window, observe_own_damage,
    padding_bytes, pixel_bytes, rgb, save_capture_and_compare_with_render, second_output_point,
    start_counted_compositor, start_scene, start_second_output_scene, top_window_geometry,
};
use render_windows_support::open_coloured_window;
use title_bar_actions_support::dispatch_until;

const ROW_PADDING: u32 = 64;
const POINTER: (u32, u32) = (300, 200);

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

#[test]
fn two_sessions_on_one_output_share_one_render() {
    let passes = Arc::new(AtomicUsize::new(0));
    let running = start_counted_compositor("capture-shared", &passes).expect("start");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let window = open_coloured_window(&mut client, LOWER_COLOUR).expect("open a window");
    window.request_frame_callback();
    window.request_presentation_feedback();
    dispatch_until(&mut client, || true);
    let mut capture =
        CaptureClient::connect_sessions(running.socket_path(), (0, 2)).expect("open two sessions");
    let shape = capture.constraints().full_shape().expect("a shm format");
    let before = passes.load(Ordering::SeqCst);

    let outcomes = capture.capture_together(shape).expect("run both captures");

    let rendered_passes = passes.load(Ordering::SeqCst) - before;
    let [first, second]: [FrameOutcome; 2] = outcomes.try_into().ok().expect("two outcomes");
    assert_eq!(
        (first.failure(), second.failure()),
        (None, None),
        "both sessions must end with ready"
    );
    assert_eq!(
        first.ready_bytes(),
        second.ready_bytes(),
        "both sessions must receive identical pixels"
    );
    assert_eq!(
        rendered_passes, 1,
        "two frames queued for one output must cost one render and one frame feedback"
    );
    let answered = || window.frame_callback_done() && window.presentation_feedback().is_some();
    assert!(
        dispatch_until(&mut client, answered),
        "the window on the captured output must receive its frame callback and presentation feedback"
    );
}

#[test]
fn repeated_captures_of_the_second_output_report_only_changed_damage() {
    let (running, mut client, [_, window]) =
        start_second_output_scene("capture-damage").expect("start the two output scene");
    let mut capture = CaptureClient::connect_to_output(running.socket_path(), 1)
        .expect("open a session on the second output");
    let shape = capture.constraints().full_shape().expect("a shm format");
    let first = capture.capture(shape).expect("run the first capture");
    assert_eq!(
        first.failure(),
        None,
        "the first capture must end with ready"
    );
    let grown = grow_window(&running, &mut client, &window).expect("the window must grow");
    let inside = second_output_point(grown).expect("the window lies on the second output");

    let second = capture.capture(shape).expect("run the second capture");

    let (width, height) = SECOND_SIZE;
    assert_eq!(
        second.failure(),
        None,
        "the second capture must end with ready"
    );
    let damage = second.damage();
    assert_eq!(
        (
            damage_covers(damage, inside),
            damage_covers(damage, (0, 0)),
            damage_covers(damage, (width - 1, height - 1)),
            damaged_area(damage) < i64::from(width * height) / 2,
        ),
        (true, false, false, true),
        "the second frame must report the changed window at {inside:?} and not the whole output: {damage:?}"
    );
}

#[test]
fn a_buffer_with_padded_rows_matches_the_rendered_output() {
    let (running, _probe, _windows) = start_scene("capture-padded").expect("start the scene");
    let mut capture = CaptureClient::connect(running.socket_path()).expect("open a session");
    let full = capture.constraints().full_shape().expect("a shm format");
    let shape = full.with_row_padding(ROW_PADDING);

    let outcome = capture.capture(shape).expect("run the capture");

    assert_eq!(
        outcome.failure(),
        None,
        "a padded buffer must end with ready"
    );
    let bytes = outcome.ready_bytes().expect("a ready frame carries bytes");
    let rendered = running.render_frame().expect("render the output");
    let row = (shape.width, ROW_PADDING);
    let pixels = pixel_bytes(bytes, row);
    assert_eq!(
        u32::try_from(pixels.len()).ok(),
        Some(shape.width * shape.height * 4),
        "every row must hold the full output width"
    );
    assert_eq!(
        first_difference(&rendered, &pixels, shape.format),
        None,
        "every row must equal the rendered row (x, y, rendered, captured)"
    );
    let padding = vec![PADDING_SENTINEL; usize::try_from(ROW_PADDING * shape.height).unwrap_or(0)];
    assert!(
        padding_bytes(bytes, row) == padding,
        "the padding bytes must keep the values the client wrote"
    );
}

#[test]
fn a_session_gets_damage_since_its_own_last_frame() {
    let observed = observe_own_damage("capture-own-damage").expect("run the scenario");

    assert_eq!(
        observed,
        OwnDamage::expected(),
        "each frame must report what changed since its session's previous frame"
    );
}

#[test]
fn a_session_without_cursor_does_not_show_the_pointer() {
    if !is_inside_fixture_theme("a_session_without_cursor_does_not_show_the_pointer") {
        return;
    }
    let running = start_cursor_compositor("capture-cursor").expect("start the compositor");
    running
        .move_pointer_to(f64::from(POINTER.0), f64::from(POINTER.1))
        .expect("move the pointer over the background");
    let mut without = CaptureClient::connect(running.socket_path()).expect("open a session");
    let mut with =
        CaptureClient::connect_painting_cursors(running.socket_path()).expect("open a session");

    let pointer_area = (POINTER, CURSOR_EDGE);
    let hidden = (
        captured_pointer_pixels(&mut without, pointer_area, SCENE_COLOUR),
        captured_pointer_pixels(&mut without, pointer_area, ARROW_COLOUR),
    );
    let shown = captured_pointer_pixels(&mut with, pointer_area, ARROW_COLOUR);

    let area = usize::try_from(CURSOR_EDGE * CURSOR_EDGE).ok();
    assert_eq!(
        (hidden, shown > Some(0)),
        ((area, Some(0)), true),
        "a session without paint_cursors must show only the scene colour where the pointer rests, and a session with paint_cursors must show pointer pixels there"
    );
}

#[test]
fn test_client_saves_png_of_output() {
    let (running, _probe, _windows) = start_scene("capture-png").expect("start the scene");
    let capture = OutputCapture::connect(running.socket_path()).expect("connect a capture client");

    let outcome = save_capture_and_compare_with_render(&running, &capture, "capture-png")
        .expect("capture and save the output");

    assert_eq!(
        (capture.output_names(), outcome),
        (vec![HEADLESS_OUTPUT.to_owned()], ComparisonOutcome::Match),
        "the saved PNG must have the output's pixel size and equal the rendered frame"
    );
}
