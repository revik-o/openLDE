#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared cursor helpers"
)]
mod cursor_support;
mod extent_support;
mod focus_support;
mod shake_support;
mod temporary_compositor;

use std::time::Duration;

use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{CursorShape, TestClient};

use cursor_support::{
    ARROW_COLOUR, BEAM_COLOUR, CURSOR_EDGE, SHAKE_LARGE_COLOUR, is_inside_shake_theme,
    start_cursor_compositor,
};
use extent_support::{Extent, extent_of};
use focus_support::{dispatch_while, geometry_of, open_coloured_window};
use shake_support::{
    EDGE_TOLERANCE, ENLARGED_EDGE, SETTLE_TIME, SHAKE_START, SHAKE_STROKES, Shake,
    pixel_at_pointer, shake_pointer,
};

const POINTER: (f64, f64) = (300.0, 200.0);
const POINTER_PIXEL: (u32, u32) = (300, 200);
const WINDOW_TITLE: &str = "Shaken";

fn shake_of(strokes: u32, begin: Duration) -> Shake {
    Shake::builder()
        .start(POINTER)
        .begin(begin)
        .strokes(strokes)
        .build()
}

fn park_pointer(running: &RunningCompositor) -> Result<(), CompositorError> {
    running.move_pointer_to_at(POINTER, Duration::ZERO)
}

#[test]
fn shaking_the_pointer_draws_a_larger_arrow() {
    if !is_inside_shake_theme("shaking_the_pointer_draws_a_larger_arrow") {
        return;
    }
    let running = start_cursor_compositor("shake-larger").expect("the step succeeds");
    park_pointer(&running).expect("park the pointer");
    let normal = extent_of(
        &running.render_frame_at(Duration::ZERO).expect("render"),
        ARROW_COLOUR,
    );

    let end =
        shake_pointer(&running, &shake_of(SHAKE_STROKES, SHAKE_START)).expect("the step succeeds");
    let enlarged = extent_of(
        &running.render_frame_at(end).expect("render"),
        SHAKE_LARGE_COLOUR,
    );

    let normal_edge = normal.map(|extent| extent.width);
    let enlarged_edge = enlarged.map(|extent| extent.width);
    assert_eq!(normal_edge, Some(CURSOR_EDGE), "the resting arrow");
    assert!(
        enlarged_edge.is_some_and(|edge| edge.abs_diff(ENLARGED_EDGE) <= EDGE_TOLERANCE),
        "a shaken pointer must be drawn four times larger ({ENLARGED_EDGE} pixels), got {enlarged_edge:?}"
    );
}

#[test]
fn the_arrow_tip_stays_at_the_pointer_while_enlarged() {
    if !is_inside_shake_theme("the_arrow_tip_stays_at_the_pointer_while_enlarged") {
        return;
    }
    let running = start_cursor_compositor("shake-tip").expect("the step succeeds");
    park_pointer(&running).expect("park the pointer");

    let end =
        shake_pointer(&running, &shake_of(SHAKE_STROKES, SHAKE_START)).expect("the step succeeds");
    let enlarged = extent_of(
        &running.render_frame_at(end).expect("render"),
        SHAKE_LARGE_COLOUR,
    );

    let tip = enlarged.as_ref().map(Extent::tip);
    let width = enlarged.as_ref().map(|extent| extent.width);
    let (tip_x, tip_y) = tip.unwrap_or_default();
    assert!(
        width.is_some_and(|edge| edge.abs_diff(ENLARGED_EDGE) <= EDGE_TOLERANCE),
        "the arrow must be enlarged before its tip can be judged, got {width:?}"
    );
    assert!(
        tip_x.abs_diff(POINTER_PIXEL.0) <= EDGE_TOLERANCE
            && tip_y.abs_diff(POINTER_PIXEL.1) <= EDGE_TOLERANCE,
        "the tip of the enlarged arrow is at {tip:?}, the pointer is at {POINTER_PIXEL:?}"
    );
}

#[test]
fn the_arrow_is_back_to_normal_one_second_after_shaking_stops() {
    if !is_inside_shake_theme("the_arrow_is_back_to_normal_one_second_after_shaking_stops") {
        return;
    }
    let running = start_cursor_compositor("shake-normal").expect("the step succeeds");
    park_pointer(&running).expect("park the pointer");

    let end =
        shake_pointer(&running, &shake_of(SHAKE_STROKES, SHAKE_START)).expect("the step succeeds");
    let shaken = extent_of(
        &running.render_frame_at(end).expect("render"),
        SHAKE_LARGE_COLOUR,
    );
    let later = extent_of(
        &running.render_frame_at(end + SETTLE_TIME).expect("render"),
        ARROW_COLOUR,
    );

    assert!(
        shaken.is_some(),
        "the arrow must be enlarged while the pointer is shaken"
    );
    assert_eq!(
        later.map(|extent| (extent.width, extent.left + 2, extent.top + 2)),
        Some((CURSOR_EDGE, POINTER_PIXEL.0, POINTER_PIXEL.1)),
        "one second after the shake the arrow must be back at its normal size and place"
    );
}

#[test]
fn the_client_cursor_returns_after_the_shake() {
    if !is_inside_shake_theme("the_client_cursor_returns_after_the_shake") {
        return;
    }
    let running = start_cursor_compositor("shake-client").expect("the step succeeds");
    let mut client = TestClient::connect(running.socket_path()).expect("the step succeeds");
    let window =
        open_coloured_window(&mut client, (WINDOW_TITLE, [90, 60, 30])).expect("the step succeeds");
    let frame = geometry_of(&running, WINDOW_TITLE).expect("the window has a geometry");
    let start = (f64::from(frame.x + 20), f64::from(frame.y + 20));
    let pointer = (
        u32::try_from(frame.x + 20).expect("a positive x"),
        u32::try_from(frame.y + 20).expect("a positive y"),
    );
    running
        .move_pointer_to_at(start, Duration::ZERO)
        .expect("the step succeeds");
    dispatch_while(&mut client, || window.pointer_events().is_empty()).expect("the step succeeds");
    client
        .set_cursor_shape(CursorShape::Text)
        .expect("the step succeeds");

    let before = pixel_at_pointer(&running, (pointer, Duration::ZERO)).expect("the step succeeds");
    let shaking = Shake::builder()
        .start(start)
        .begin(SHAKE_START)
        .strokes(SHAKE_STROKES)
        .build();
    let end = shake_pointer(&running, &shaking).expect("the step succeeds");
    let during = pixel_at_pointer(&running, (pointer, end)).expect("the step succeeds");
    let after =
        pixel_at_pointer(&running, (pointer, end + SETTLE_TIME)).expect("the step succeeds");

    assert_eq!(
        (before, during, after),
        (
            Some(BEAM_COLOUR),
            Some(SHAKE_LARGE_COLOUR),
            Some(BEAM_COLOUR)
        ),
        "the client's text cursor must give way to the enlarged theme arrow while shaking and return after"
    );
}

#[test]
fn frames_are_scheduled_only_while_the_size_changes() {
    if !is_inside_shake_theme("frames_are_scheduled_only_while_the_size_changes") {
        return;
    }
    let running = start_cursor_compositor("shake-frames").expect("the step succeeds");
    park_pointer(&running).expect("park the pointer");
    let resting = running
        .frame_wanted_at(Duration::from_millis(50))
        .expect("the step succeeds");

    let growing_end =
        shake_pointer(&running, &shake_of(10, SHAKE_START)).expect("the step succeeds");
    let growing = running
        .frame_wanted_at(growing_end)
        .expect("the step succeeds");
    running
        .render_frame_at(growing_end)
        .expect("the step succeeds");
    let end =
        shake_pointer(&running, &shake_of(SHAKE_STROKES, growing_end)).expect("the step succeeds");
    running.render_frame_at(end).expect("the step succeeds");
    let enlarged = running.frame_wanted_at(end).expect("the step succeeds");
    let shrinking_time = end + Duration::from_millis(300);
    let shrinking = running
        .frame_wanted_at(shrinking_time)
        .expect("the step succeeds");
    running
        .render_frame_at(shrinking_time)
        .expect("the step succeeds");
    running
        .render_frame_at(end + SETTLE_TIME)
        .expect("the step succeeds");
    let normal = running
        .frame_wanted_at(end + SETTLE_TIME * 2)
        .expect("the step succeeds");

    assert_eq!(
        (resting, growing, enlarged, shrinking, normal),
        (false, true, false, true, false),
        "frames wanted at rest, while growing, while enlarged and steady, while shrinking, and back at rest"
    );
}

#[test]
fn an_enlarged_arrow_uses_a_larger_theme_image() {
    if !is_inside_shake_theme("an_enlarged_arrow_uses_a_larger_theme_image") {
        return;
    }
    let running = start_cursor_compositor("shake-image").expect("the step succeeds");
    park_pointer(&running).expect("park the pointer");
    let before =
        pixel_at_pointer(&running, (POINTER_PIXEL, Duration::ZERO)).expect("the step succeeds");

    let end =
        shake_pointer(&running, &shake_of(SHAKE_STROKES, SHAKE_START)).expect("the step succeeds");
    let frame = running.render_frame_at(end).expect("the step succeeds");

    assert_eq!(
        (
            before,
            frame.pixel_at(POINTER_PIXEL.0, POINTER_PIXEL.1),
            extent_of(&frame, ARROW_COLOUR).is_none()
        ),
        (Some(ARROW_COLOUR), Some(SHAKE_LARGE_COLOUR), true),
        "four times 8 pixels needs the 48 pixel image of the theme, not the 8 pixel one stretched"
    );
}
