use std::iter::repeat_with;

use openlde_end_to_end_testing::TestWindow;
use openlde_window_management::Rectangle;

use crate::resize_support::{
    drag_and_release, release_without_motion, right_of, settle, top_left_of,
};
use crate::title_bar_actions_support::{
    DRAG_DOWN, DRAG_RIGHT, TitleBarDesktop, dispatch_until, drag_area_point, frame_of,
};

pub const TITLE: &str = "Resized";
pub const SHORTFALL: (i32, i32) = (5, 3);
pub const NEAR_LEFT: i32 = 15;
const OUTSIDE_EDGE: i32 = 4;
const MOST_CONFIGURES: usize = 8;

pub fn settle_press_and_drag(
    desktop: &mut TitleBarDesktop,
    press: (i32, i32),
    travel: i32,
) -> Option<()> {
    settle(desktop)?;
    desktop.press_at(press).ok()?;
    desktop.move_pointer((press.0 + travel, press.1)).ok()
}

pub fn release_ends_resize(desktop: &mut TitleBarDesktop, window: &TestWindow) -> bool {
    release_without_motion(desktop).is_some()
        && dispatch_until(&mut desktop.client, || !window.is_configured_resizing())
}

pub fn drag_top_left_unanswered(desktop: &mut TitleBarDesktop) -> Option<(TestWindow, Rectangle)> {
    let window = desktop.open_window(TITLE).ok()?;
    let before = frame_of(&desktop.running, TITLE)?;
    settle(desktop)?;
    window.hold_configures();
    let top_left = top_left_of(before);
    let outwards = (top_left.0 - DRAG_RIGHT, top_left.1 - DRAG_DOWN);
    drag_and_release(desktop, (top_left, outwards))?;
    Some((window, before))
}

pub fn drag_right_edge_unanswered(
    desktop: &mut TitleBarDesktop,
    travel: i32,
) -> Option<TestWindow> {
    let window = desktop.open_window(TITLE).ok()?;
    drag_right_edge_of(desktop, window, travel)
}

pub fn drag_right_edge_of(
    desktop: &mut TitleBarDesktop,
    window: TestWindow,
    travel: i32,
) -> Option<TestWindow> {
    let before = frame_of(&desktop.running, TITLE)?;
    settle(desktop)?;
    window.hold_configures();
    let press = right_of(before);
    drag_and_release(desktop, (press, (press.0 + travel, press.1)))?;
    settle(desktop)?;
    Some(window)
}

pub fn answer_every_configure(
    desktop: &mut TitleBarDesktop,
    window: &TestWindow,
) -> Vec<(i32, i32)> {
    answer_every_configure_with(desktop, window, (0, 0))
}

pub fn answer_every_configure_with(
    desktop: &mut TitleBarDesktop,
    window: &TestWindow,
    shortfall: (i32, i32),
) -> Vec<(i32, i32)> {
    repeat_with(|| desktop.client.answer_held_configure(window, shortfall))
        .map_while(Result::ok)
        .take(MOST_CONFIGURES)
        .collect()
}

pub fn rounded_down(asked: Rectangle) -> Rectangle {
    Rectangle {
        x: asked.x + SHORTFALL.0,
        y: asked.y + SHORTFALL.1,
        width: asked.width - SHORTFALL.0,
        height: asked.height - SHORTFALL.1,
    }
}

pub fn left_of(frame: Rectangle) -> (i32, i32) {
    (frame.x - OUTSIDE_EDGE, frame.y + frame.height / 2)
}

pub fn drag_title_bar_by(desktop: &mut TitleBarDesktop, travel: i32) -> Option<Rectangle> {
    let frame = frame_of(&desktop.running, TITLE)?;
    let press = drag_area_point(frame);
    desktop.press_at(press).ok()?;
    desktop.release_at((press.0 + travel, press.1)).ok()?;
    settle(desktop)?;
    frame_of(&desktop.running, TITLE)
}

pub fn move_to_left(desktop: &mut TitleBarDesktop) -> Option<Rectangle> {
    let frame = frame_of(&desktop.running, TITLE)?;
    drag_title_bar_by(desktop, NEAR_LEFT - frame.x)
}
