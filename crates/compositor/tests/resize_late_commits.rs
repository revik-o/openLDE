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

use std::iter::repeat_with;

use openlde_end_to_end_testing::TestWindow;
use openlde_window_management::Rectangle;

use resize_support::{
    CONTENT, bottom_right_of, configures, drag_and_release, frame_after_commit, grown_up_left,
    release_without_motion, right_of, settle, top_left_of, widened,
};
use title_bar_actions_support::{
    DRAG_DOWN, DRAG_RIGHT, RIGHT_BUTTON, TitleBarDesktop, dispatch_until, drag_area_point,
    frame_of, start_desktop,
};

const TITLE: &str = "Resized";
const SECOND_RIGHT: i32 = 60;
const SECOND_DOWN: i32 = 40;
const SHORTFALL: (i32, i32) = (5, 3);
const LOWERED_HEIGHT: i32 = 110;
const OUTPUT_LEFT: i32 = 0;
const NEAR_LEFT: i32 = 15;
const FIRST_TRAVEL: i32 = 10;
const FURTHER_TRAVEL: i32 = 50;
const RAISED_WIDTH: i32 = 230;
const OUTSIDE_EDGE: i32 = 4;

fn settle_press_and_drag(
    desktop: &mut TitleBarDesktop,
    press: (i32, i32),
    travel: i32,
) -> Option<()> {
    settle(desktop)?;
    desktop.press_at(press).ok()?;
    desktop.move_pointer((press.0 + travel, press.1)).ok()
}

fn release_ends_resize(desktop: &mut TitleBarDesktop, window: &TestWindow) -> bool {
    release_without_motion(desktop).is_some()
        && dispatch_until(&mut desktop.client, || !window.is_configured_resizing())
}

fn drag_top_left_unanswered(desktop: &mut TitleBarDesktop) -> Option<(TestWindow, Rectangle)> {
    let window = desktop.open_window(TITLE).ok()?;
    let before = frame_of(&desktop.running, TITLE)?;
    settle(desktop)?;
    window.hold_configures();
    let top_left = top_left_of(before);
    let outwards = (top_left.0 - DRAG_RIGHT, top_left.1 - DRAG_DOWN);
    drag_and_release(desktop, (top_left, outwards))?;
    Some((window, before))
}

fn rounded_down(asked: Rectangle) -> Rectangle {
    Rectangle {
        x: asked.x + SHORTFALL.0,
        y: asked.y + SHORTFALL.1,
        width: asked.width - SHORTFALL.0,
        height: asked.height - SHORTFALL.1,
    }
}

fn left_of(frame: Rectangle) -> (i32, i32) {
    (frame.x - OUTSIDE_EDGE, frame.y + frame.height / 2)
}

fn move_to_left(desktop: &mut TitleBarDesktop) -> Option<Rectangle> {
    let frame = frame_of(&desktop.running, TITLE)?;
    let press = drag_area_point(frame);
    desktop.press_at(press).ok()?;
    desktop
        .release_at((press.0 + NEAR_LEFT - frame.x, press.1))
        .ok()?;
    settle(desktop)?;
    frame_of(&desktop.running, TITLE)
}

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
