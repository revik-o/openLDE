#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared resize helpers"
)]
mod resize_support;
#[expect(
    dead_code,
    unused_imports,
    reason = "this test binary uses only a part of the shared title bar helpers"
)]
mod title_bar_actions_support;

mod enter_count_support;
#[path = "resize_support/late_configures.rs"]
mod late_configures;
#[expect(
    dead_code,
    reason = "this test binary uses only the output record builder of the hotplug helpers"
)]
#[path = "output_hotplug_support/records.rs"]
mod records;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared resize helpers"
)]
#[path = "resize_support/unanswered.rs"]
mod unanswered;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared resize helpers"
)]
#[path = "resize_support/unplugged.rs"]
mod unplugged;

use late_configures::{
    answered_frame_widths, drag_bottom_edge, drag_right_edge_in_steps, drag_right_then_bottom_edge,
    open_wide_padded_window,
};
use openlde_end_to_end_testing::TestWindow;
use resize_support::settle;
use title_bar_actions_support::{DRAG_DOWN, frame_of, start_desktop};
use unanswered::{TITLE, answer_every_configure_with};
const DESKTOP_WIDTH: i32 = 1920;

use unplugged::{
    OUTPUT_LEFT, PADDING, REMAINING_WIDTH, connect_removable_output, disconnect_removable_output,
};

#[test]
fn a_client_answering_queued_configures_in_order_is_shrunk_once() {
    let mut desktop = start_desktop("resize-late-in-order").expect("start the compositor");
    connect_removable_output(&desktop).expect("connect the narrow and the second output");
    let window = drag_right_edge_in_steps(&mut desktop).expect("drag the right edge in steps");
    disconnect_removable_output(&desktop).expect("unplug the second output");
    settle(&mut desktop).expect("follow the removal");
    let answered = answer_every_configure_with(&mut desktop, &window, (-PADDING, 0));
    let frame = frame_of(&desktop.running, TITLE).expect("read the final frame");

    assert_eq!(
        (
            answered.len() > 1,
            frame.x >= OUTPUT_LEFT,
            frame.x + frame.width
        ),
        (true, true, REMAINING_WIDTH),
        "the client committed the queued configures {answered:?} in order after the second output was removed; the final frame {frame:?} must be the largest that fits the remaining {REMAINING_WIDTH} pixel output"
    );
}

#[test]
fn a_bottom_edge_drag_keeps_a_wide_padded_window_width() {
    let mut desktop = start_desktop("resize-bottom-padded").expect("start the compositor");
    let window = open_wide_padded_window(&mut desktop).expect("open the wide padded window");
    let started = frame_of(&desktop.running, TITLE).expect("read the frame before the drag");
    drag_bottom_edge(&mut desktop, &window, DRAG_DOWN).expect("drag the bottom edge");
    let widths = answered_frame_widths(&mut desktop, &window, (-PADDING, 0));

    let first = widths.first().and_then(|(width, _)| *width);
    let steady = widths.iter().all(|(width, _)| *width == first);
    assert_eq!(
        (first.is_some_and(|width| width > DESKTOP_WIDTH), steady),
        (true, true),
        "after a drag of the bottom edge only, every committed frame of the padded window {started:?} must keep the width of the first one, which is wider than the {DESKTOP_WIDTH} pixel desktop; the committed frame widths and configures were {widths:?}"
    );
}

#[test]
fn a_late_right_edge_commit_after_a_bottom_edge_drag_still_fits() {
    let mut desktop = start_desktop("resize-late-edges").expect("start the compositor");
    connect_removable_output(&desktop).expect("connect the narrow and the second output");
    let window: TestWindow =
        drag_right_then_bottom_edge(&mut desktop).expect("drag the right edge, then the bottom");
    disconnect_removable_output(&desktop).expect("unplug the second output");
    settle(&mut desktop).expect("follow the removal");
    let first = desktop
        .client
        .answer_held_configure(&window, (-PADDING, 0))
        .expect("answer the held right edge configure first");
    settle(&mut desktop).expect("let the compositor react to the late commit");
    let later = answer_every_configure_with(&mut desktop, &window, (-PADDING, 0));
    let frame = frame_of(&desktop.running, TITLE).expect("read the final frame");

    let corrective = later
        .iter()
        .any(|&(width, _)| width + PADDING <= REMAINING_WIDTH);
    assert_eq!(
        (corrective, frame.x + frame.width <= REMAINING_WIDTH),
        (true, true),
        "after the held right edge configure {first:?} was committed past the bottom edge drag and the unplug, the compositor must send a configure narrow enough for the {REMAINING_WIDTH} pixel output with the {PADDING} pixel padding; the later configures were {later:?} and the final frame {frame:?} must end at most at {REMAINING_WIDTH}"
    );
}
