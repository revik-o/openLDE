mod enter_count_support;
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

#[expect(
    dead_code,
    reason = "this test binary uses only the output record builder of the hotplug helpers"
)]
#[path = "output_hotplug_support/records.rs"]
mod records;
#[path = "resize_support/unanswered.rs"]
mod unanswered;
#[path = "resize_support/unplugged.rs"]
mod unplugged;

use std::iter::repeat_with;

use openlde_window_management::Rectangle;

use resize_support::{
    CONTENT, bottom_right_of, configures, drag_and_release, frame_after_commit, grown_up_left,
    right_of, settle, widened,
};
use title_bar_actions_support::{DRAG_DOWN, DRAG_RIGHT, RIGHT_BUTTON, frame_of, start_desktop};
use unanswered::{
    NEAR_LEFT, SHORTFALL, TITLE, answer_every_configure, answer_every_configure_with,
    drag_right_edge_unanswered, drag_title_bar_by, drag_top_left_unanswered, left_of, move_to_left,
    release_ends_resize, rounded_down, settle_press_and_drag,
};
use unplugged::{
    OUTPUT_LEFT, PADDING, REMAINING_WIDTH, SHRINK, connect_removable_output,
    disconnect_removable_output, drag_padded_right_edge, shrink_on_removable_output,
};

const SECOND_RIGHT: i32 = 60;
const SECOND_DOWN: i32 = 40;
const LOWERED_HEIGHT: i32 = 110;
const FIRST_TRAVEL: i32 = 10;
const FURTHER_TRAVEL: i32 = 50;
const RAISED_WIDTH: i32 = 230;
const DEFAULT_WIDTH: i32 = 1920;
const BEYOND_REMAINING: i32 = 520;

#[test]
fn drags_on_two_edges_before_a_commit_keep_both_anchors() {
    let mut desktop = start_desktop("resize-two-edges").expect("start the compositor");
    let (window, before) =
        drag_top_left_unanswered(&mut desktop).expect("drag the top-left corner");
    let bottom_right = bottom_right_of(before);
    let further = (bottom_right.0 + SECOND_RIGHT, bottom_right.1 + SECOND_DOWN);
    drag_and_release(&desktop, (bottom_right, further)).expect("drag the bottom-right corner");
    let mut answer = || {
        desktop
            .client
            .answer_held_configure(&window, SHORTFALL)
            .expect("answer a configure")
    };
    let first_sizes = (answer(), answer());
    let after_first = frame_of(&desktop.running, TITLE);
    let second_size = answer();
    let after_second = frame_of(&desktop.running, TITLE);

    let first = (CONTENT.0 + DRAG_RIGHT, CONTENT.1 + DRAG_DOWN);
    let second = (first.0 + SECOND_RIGHT, first.1 + SECOND_DOWN);
    let asked = grown_up_left(before);
    let rounded = rounded_down(asked);
    let both = Rectangle {
        width: asked.width + SECOND_RIGHT - SHORTFALL.0,
        height: asked.height + SECOND_DOWN - SHORTFALL.1,
        ..asked
    };
    assert_eq!(
        (first_sizes, after_first, second_size, after_second),
        ((first, first), Some(rounded), second, Some(both)),
        "a client committing {SHORTFALL:?} less than configured must keep the right and bottom edges of {before:?} after the first drag, then the left and top edges of {asked:?} after the second"
    );
}

#[test]
fn lowered_maximum_height_caps_the_release_configure() {
    let mut desktop = start_desktop("resize-lowered-height").expect("start the compositor");
    let window = desktop.open_window(TITLE).expect("open the window");
    let press = right_of(frame_of(&desktop.running, TITLE).expect("read the window frame"));
    settle_press_and_drag(&mut desktop, press, DRAG_RIGHT).expect("drag the right edge");
    let wider = (CONTENT.0 + DRAG_RIGHT, CONTENT.1);
    let began = configures(&mut desktop.client, &window, wider);
    window.set_maximum_size((0, LOWERED_HEIGHT));
    settle(&mut desktop).expect("commit the lowered maximum height");
    let ended = release_ends_resize(&mut desktop, &window);

    assert_eq!(
        (began, ended, window.latest_configure_size()),
        (true, true, Some((wider.0, LOWERED_HEIGHT))),
        "after the client committed a maximum height of {LOWERED_HEIGHT} during a right-edge drag from {press:?}, the configure sent on release must respect it"
    );
}

#[test]
fn raised_minimum_near_the_monitor_edge_stays_inside_the_output() {
    let mut desktop = start_desktop("resize-raised").expect("start the compositor");
    let window = desktop.open_window(TITLE).expect("open the window");
    let near = move_to_left(&mut desktop).expect("move the window left");
    let press = left_of(near);
    settle_press_and_drag(&mut desktop, press, -FIRST_TRAVEL).expect("drag the left edge");
    let began = configures(
        &mut desktop.client,
        &window,
        (CONTENT.0 + FIRST_TRAVEL, CONTENT.1),
    );
    window.set_minimum_size((RAISED_WIDTH, 0));
    settle(&mut desktop).expect("commit the raised minimum width");
    desktop
        .move_pointer((press.0 - FURTHER_TRAVEL, press.1))
        .expect("drag further");
    settle(&mut desktop).expect("receive the configures");
    let ended = release_ends_resize(&mut desktop, &window);
    let expected = Rectangle {
        x: OUTPUT_LEFT,
        ..widened(near, RAISED_WIDTH - CONTENT.0)
    };
    let frame = frame_after_commit(&mut desktop, TITLE, expected);

    assert_eq!(
        (near.x, began, ended, frame),
        (NEAR_LEFT, true, true, Some(expected)),
        "a minimum width of {RAISED_WIDTH} committed during a left-edge drag of the frame {near:?} must keep the frame inside the output, so the anchored right edge yields"
    );
}

#[test]
fn click_on_another_edge_before_a_commit_keeps_the_first_anchor() {
    let mut desktop = start_desktop("resize-edge-click").expect("start the compositor");
    let (window, before) =
        drag_top_left_unanswered(&mut desktop).expect("drag the top-left corner");
    let bottom_right = bottom_right_of(before);
    drag_and_release(&desktop, (bottom_right, bottom_right))
        .expect("click the bottom-right corner without motion");
    let answered: Vec<(i32, i32)> =
        repeat_with(|| desktop.client.answer_held_configure(&window, SHORTFALL))
            .map_while(Result::ok)
            .collect();
    let frame = frame_of(&desktop.running, TITLE);

    let asked = grown_up_left(before);
    let rounded = rounded_down(asked);
    let first = (CONTENT.0 + DRAG_RIGHT, CONTENT.1 + DRAG_DOWN);
    assert_eq!(
        (answered, frame),
        (vec![first, first], Some(rounded)),
        "a click on the bottom-right edge without motion must send no further configure and must keep the right and bottom edges of {before:?} after a client committing {SHORTFALL:?} less than the first drag asked"
    );
}

#[test]
fn releasing_the_starting_button_ends_the_resize_while_another_is_held() {
    let mut desktop = start_desktop("resize-other-button").expect("start the compositor");
    let window = desktop.open_window(TITLE).expect("open the window");
    let press = right_of(frame_of(&desktop.running, TITLE).expect("read the window frame"));
    settle_press_and_drag(&mut desktop, press, DRAG_RIGHT).expect("drag the right edge");
    let began = configures(
        &mut desktop.client,
        &window,
        (CONTENT.0 + DRAG_RIGHT, CONTENT.1),
    ) && window.is_configured_resizing();
    desktop
        .running
        .press_pointer_button(RIGHT_BUTTON)
        .expect("press the right button");
    let ended = release_ends_resize(&mut desktop, &window);
    desktop
        .running
        .release_pointer_button(RIGHT_BUTTON)
        .expect("release the right button");

    assert_eq!(
        (began, ended),
        (true, true),
        "releasing the left button that started a resize at {press:?} must drop the resizing state although the right button is still held"
    );
}

#[test]
fn a_late_commit_after_a_move_stays_inside_the_output() {
    let mut desktop = start_desktop("resize-late-move").expect("start the compositor");
    let window = drag_right_edge_unanswered(&mut desktop, DRAG_RIGHT).expect("drag the right edge");
    let shown = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let travel = DEFAULT_WIDTH - (shown.x + shown.width);
    let moved = drag_title_bar_by(&mut desktop, travel).expect("move flush with the right edge");
    let answered = answer_every_configure(&mut desktop, &window);
    let frame = frame_of(&desktop.running, TITLE);

    let wider = CONTENT.0 + DRAG_RIGHT;
    let inside = Rectangle {
        x: DEFAULT_WIDTH - wider,
        width: wider,
        ..moved
    };
    assert_eq!(
        (moved.x + moved.width, answered.last(), frame),
        (DEFAULT_WIDTH, Some(&(wider, CONTENT.1)), Some(inside)),
        "a window moved flush with the right output edge to {moved:?} before the client committed the width {wider} must still be kept inside the {DEFAULT_WIDTH} pixel output"
    );
}

#[test]
fn a_late_commit_after_an_output_is_removed_fits_the_remaining_output() {
    let mut desktop = start_desktop("resize-late-unplug").expect("start the compositor");
    connect_removable_output(&desktop).expect("connect the narrow and the second output");
    let window = drag_right_edge_unanswered(&mut desktop, BEYOND_REMAINING)
        .expect("drag the right edge onto the second output");
    disconnect_removable_output(&desktop).expect("unplug the second output");
    settle(&mut desktop).expect("follow the removal");
    let answered = answer_every_configure(&mut desktop, &window);
    let frame = frame_of(&desktop.running, TITLE);
    let configured = window.latest_configure_size();

    let asked_wider = answered
        .first()
        .is_some_and(|&(width, _)| width > REMAINING_WIDTH);
    let fitted = frame.map(|frame| {
        (
            frame.x >= OUTPUT_LEFT,
            frame.x + frame.width <= REMAINING_WIDTH,
            configured.map(|(width, _)| width) == Some(frame.width),
        )
    });
    assert_eq!(
        (asked_wider, fitted),
        (true, Some((true, true, true))),
        "after the second output was removed, the client committed the configures {answered:?}; the frame {frame:?} must fit the remaining {REMAINING_WIDTH} pixel output and match the latest configure {configured:?}"
    );
}

#[test]
fn a_late_padded_commit_after_an_output_is_removed_fits_the_remaining_output() {
    let mut desktop = start_desktop("resize-late-padded").expect("start the compositor");
    connect_removable_output(&desktop).expect("connect the narrow and the second output");
    let window = drag_padded_right_edge(&mut desktop, BEYOND_REMAINING)
        .expect("drag the right edge onto the second output");
    disconnect_removable_output(&desktop).expect("unplug the second output");
    settle(&mut desktop).expect("follow the removal");
    let answered = answer_every_configure_with(&mut desktop, &window, (-PADDING, 0));
    let frame = frame_of(&desktop.running, TITLE);
    let configured = window.latest_configure_size();

    let asked_wider = answered
        .first()
        .is_some_and(|&(width, _)| width + PADDING > REMAINING_WIDTH);
    let fitted = frame.map(|frame| {
        (
            frame.x >= OUTPUT_LEFT,
            frame.x + frame.width <= REMAINING_WIDTH,
            configured.map(|(width, _)| width + PADDING) == Some(frame.width),
        )
    });
    assert_eq!(
        (asked_wider, fitted),
        (true, Some((true, true, true))),
        "after the second output was removed, the client committed buffers {PADDING} pixels wider than the configures {answered:?}; the frame {frame:?} measured from the buffer must fit the remaining {REMAINING_WIDTH} pixel output and exceed the latest configure {configured:?} by the padding"
    );
}

#[test]
fn a_late_commit_after_a_relocation_keeps_the_relocated_place() {
    let mut desktop = start_desktop("resize-late-relocated").expect("start the compositor");
    connect_removable_output(&desktop).expect("connect the narrow and the second output");
    let window = shrink_on_removable_output(&mut desktop, -SHRINK)
        .expect("drag the right edge on the second output");
    let before = frame_of(&desktop.running, TITLE).expect("read the frame before the removal");
    disconnect_removable_output(&desktop).expect("unplug the second output");
    settle(&mut desktop).expect("follow the removal");
    let relocated = frame_of(&desktop.running, TITLE).expect("read the relocated frame");
    let answered = answer_every_configure(&mut desktop, &window);
    let frame = frame_of(&desktop.running, TITLE);

    let narrower = Rectangle {
        width: before.width - SHRINK,
        ..relocated
    };
    assert_eq!(
        (
            relocated.x + relocated.width <= REMAINING_WIDTH,
            answered.last(),
            frame
        ),
        (true, Some(&(narrower.width, CONTENT.1)), Some(narrower)),
        "after the second output was removed the window {before:?} was relocated to {relocated:?}; the late commit of the narrower width {} must keep the relocated place",
        narrower.width
    );
}
