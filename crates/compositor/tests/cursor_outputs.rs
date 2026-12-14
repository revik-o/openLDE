mod client_support;
mod cursor_outputs_support;
mod screens_support;
mod temporary_compositor;

use client_support::exchange_with_compositor;
use cursor_outputs_support::{
    RESTING_POINT, TestResult, badged_cursor_across_seam, cursor_over_window, output,
    side_by_side_outputs,
};
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{CursorImage, PresentationFeedback, TestClient};
use openlde_window_management::{OutputIdentifier, OutputRecord};

const SCALE_BOUNDARY_POINT: (f64, f64) = (1949.6, 100.0);
const PAST_LAST_COLUMN_POINT: (f64, f64) = (1828.7, 100.0);
const SCALED_LAST_COLUMN_POINT: (f64, f64) = (3839.6, 100.0);
const CURSOR_EDGE: u32 = 32;

fn square_cursor(edge: u32, hotspot: (i32, i32)) -> CursorImage {
    CursorImage::builder()
        .size((edge, edge))
        .hotspot(hotspot)
        .build()
}

fn outputs_of_cursor_with_hotspot(name: &str, hotspot: (i32, i32)) -> TestResult<Vec<String>> {
    outputs_of_cursor_on((name, side_by_side_outputs()), RESTING_POINT, hotspot)
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

fn outputs_of_cursor_on(
    screens: (&str, Vec<OutputRecord>),
    resting_point: (f64, f64),
    hotspot: (i32, i32),
) -> TestResult<Vec<String>> {
    let image = square_cursor(CURSOR_EDGE, hotspot);
    let (_running, client, _window) = cursor_over_window(screens, resting_point, image)?;
    Ok(sorted(client.cursor_outputs()))
}

fn after_each_output_presents<Seen>(
    running: &RunningCompositor,
    client: &mut TestClient,
    seen: impl Fn(&TestClient) -> Seen,
) -> TestResult<(Seen, Seen)> {
    let mut present = |identifier| -> TestResult<Seen> {
        running
            .present_output(OutputIdentifier::new(identifier))
            .map_err(|error| format!("{error:?}"))?;
        exchange_with_compositor(client).map_err(|error| format!("{error:?}"))?;
        Ok(seen(client))
    };
    Ok((present(1)?, present(2)?))
}

#[test]
fn a_cursor_near_an_edge_enters_the_output_its_hotspot_reaches_into() {
    let outputs = outputs_of_cursor_with_hotspot("cursor-across-edge", (30, 0))
        .expect("set a cursor over a window on the second output");

    assert_eq!(
        outputs,
        ["TEST-1", "TEST-2"],
        "a 32x32 cursor with hotspot (30, 0) at x 1290 spans x 1260 to 1292, so it must enter both outputs"
    );
}

#[test]
fn a_cursor_with_a_zero_hotspot_stays_on_one_output() {
    let outputs = outputs_of_cursor_with_hotspot("cursor-inside-output", (0, 0))
        .expect("set a cursor over a window on the second output");

    assert_eq!(
        outputs,
        ["TEST-2"],
        "a 32x32 cursor with hotspot (0, 0) at x 1290 spans x 1290 to 1322, so it must stay on the second output"
    );
}

#[test]
fn a_cursor_painting_one_pixel_column_of_a_scaled_output_enters_it() {
    let outputs = vec![
        output(1, "TEST-1", (3840, 2160, 2.0)),
        output(2, "TEST-2", (1280, 720, 1.0)),
    ];
    let entered = outputs_of_cursor_on(
        ("cursor-on-scaled-edge", outputs),
        SCALE_BOUNDARY_POINT,
        (30, 0),
    )
    .expect("set a cursor over a window on the second output");

    assert_eq!(
        entered,
        ["TEST-1", "TEST-2"],
        "a 32x32 cursor with hotspot (30, 0) at x 1949.6 starts at x 1919.6, which rounds to \
         pixel column 3839 of the 2x output, so it must enter both outputs"
    );
}

#[test]
fn a_cursor_starting_past_the_last_pixel_column_of_a_scaled_output_does_not_enter_it() {
    let outputs = vec![
        output(1, "TEST-1", (3200, 1800, 1.75)),
        output(2, "TEST-2", (1280, 720, 1.0)),
    ];
    let entered = outputs_of_cursor_on(
        ("cursor-past-scaled-edge", outputs),
        PAST_LAST_COLUMN_POINT,
        (0, 0),
    )
    .expect("set a cursor over a window at the seam of the two outputs");

    assert_eq!(
        entered,
        ["TEST-2"],
        "a 32x32 cursor with hotspot (0, 0) at x 1828.7 starts at pixel column 3200 of the \
         1.75x output, past its last column 3199, so it must enter only the 1x output"
    );
}

#[test]
fn a_cursor_drawn_only_on_a_scaled_output_gets_its_frame_callback_from_that_output() {
    let outputs = vec![
        output(1, "TEST-1", (1920, 1080, 1.0)),
        output(2, "TEST-2", (3840, 2160, 2.0)),
    ];
    let (running, mut client, _window) = cursor_over_window(
        ("cursor-frame-on-scaled-edge", outputs),
        SCALED_LAST_COLUMN_POINT,
        square_cursor(CURSOR_EDGE, (0, 0)),
    )
    .expect("set a cursor over a window at the right edge of the second output");

    running
        .present_output(OutputIdentifier::new(2))
        .expect("present the 2x output");
    exchange_with_compositor(&mut client).expect("receive the events of that frame");

    assert!(
        client.cursor_frame_callback_done(),
        "a cursor at x 3839.6 is drawn only on the last pixel column of the 2x output, so a \
         frame of that output must complete the cursor surface's frame callback"
    );
}

#[test]
fn each_surface_of_a_cursor_tree_enters_only_the_outputs_it_is_drawn_on() {
    let (_running, client, _window) =
        badged_cursor_across_seam("cursor-badge-across-seam", (24, 0))
            .expect("set a cursor with a badge over a window on the second output");

    assert_eq!(
        (
            sorted(client.cursor_outputs()),
            sorted(client.cursor_badge_outputs())
        ),
        (vec!["TEST-1".to_owned()], vec!["TEST-2".to_owned()]),
        "the 16x16 root spans x 1260 to 1276 and its 8x8 badge x 1284 to 1292, so (root, badge) \
         must each enter only the output it is drawn on"
    );
}

#[test]
fn the_pointer_output_paces_a_cursor_drawn_across_a_seam() {
    let (running, mut client, _window) =
        badged_cursor_across_seam("cursor-badge-with-gap", (40, 0))
            .expect("set a cursor with a distant badge over a window on the second output");

    let done = after_each_output_presents(
        &running,
        &mut client,
        TestClient::cursor_frame_callback_done,
    )
    .expect("present both outputs");

    assert_eq!(
        done,
        (false, true),
        "the pointer is on TEST-2 and the root is drawn on TEST-1, so the root's frame callback \
         must be (pending after TEST-1 presents, done after TEST-2 presents)"
    );
}

#[test]
fn the_pointer_output_takes_the_feedback_of_a_cursor_root_drawn_only_on_another_output() {
    let (running, mut client, _window) =
        badged_cursor_across_seam("cursor-badge-root-feedback", (24, 0))
            .expect("set a cursor with a badge over a window on the second output");
    client
        .request_cursor_presentation_feedback()
        .expect("ask for the cursor root's presentation feedback");

    let feedback = after_each_output_presents(
        &running,
        &mut client,
        TestClient::cursor_presentation_feedback,
    )
    .expect("present both outputs");

    assert!(
        matches!(
            feedback,
            (None, Some(PresentationFeedback::Presented { .. }))
        ),
        "the root is drawn only on TEST-1, its badge only on TEST-2 and the pointer is on TEST-2, \
         so the root's feedback must be (pending after TEST-1 presents, presented after TEST-2 \
         presents), got {feedback:?}"
    );
}

#[test]
fn a_cursor_across_a_seam_gets_presentation_feedback_only_from_the_pointer_output() {
    let (running, mut client, _window) = cursor_over_window(
        ("cursor-feedback-across-seam", side_by_side_outputs()),
        RESTING_POINT,
        square_cursor(CURSOR_EDGE, (30, 0)),
    )
    .expect("set a cursor across the seam over a window on the second output");
    client
        .request_cursor_presentation_feedback()
        .expect("ask for the cursor's presentation feedback");

    let (after_neighbour, after_pointer_output) = after_each_output_presents(
        &running,
        &mut client,
        TestClient::cursor_presentation_feedback,
    )
    .expect("present both outputs");

    assert!(
        matches!(
            (after_neighbour, after_pointer_output),
            (None, Some(PresentationFeedback::Presented { .. }))
        ),
        "the cursor is drawn on both outputs with the pointer on TEST-2, so its feedback must be \
         pending after TEST-1 presents and presented after TEST-2 presents, got \
         {after_neighbour:?} and then {after_pointer_output:?}"
    );
}
