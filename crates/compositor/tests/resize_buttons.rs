#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared cursor helpers"
)]
mod cursor_support;
mod enter_count_support;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared resize helpers"
)]
mod resize_support;
mod temporary_compositor;
#[expect(
    dead_code,
    unused_imports,
    reason = "this test binary uses only a part of the shared title bar helpers"
)]
mod title_bar_actions_support;

use openlde_end_to_end_testing::TestClient;

use cursor_support::{ARROW_COLOUR, is_inside_fixture_theme, start_cursor_compositor};
use resize_support::{CONTENT, cursor_at, request, right_of};
use title_bar_actions_support::{
    RIGHT_BUTTON, button_event_count, content_point, dispatch_until, frame_of, point_beside,
    press_count, start_desktop,
};

const TITLE: &str = "Resized";
const LEFT_BUTTON: u32 = 0x110;
const SMALL_DRAG: i32 = 20;
const BEYOND_DRAG: i32 = 60;

#[test]
fn two_buttons_over_content_deliver_both_releases() {
    let mut desktop = start_desktop("resize-two-buttons").expect("start the compositor");
    let window = desktop.open_window(TITLE).expect("open the window");
    let frame = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let content = content_point(frame);
    desktop.press_at(content).expect("press the left button");
    desktop
        .running
        .press_pointer_button(RIGHT_BUTTON)
        .expect("press the right button");
    desktop
        .running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the left button");
    desktop
        .move_pointer(point_beside(frame))
        .expect("move outside the window");
    desktop
        .running
        .release_pointer_button(RIGHT_BUTTON)
        .expect("release the right button");
    dispatch_until(&mut desktop.client, || button_event_count(&window) >= 4);
    let presses = press_count(&window);
    let releases = button_event_count(&window) - presses;

    assert_eq!(
        (presses, releases),
        (2, 2),
        "a client pressed with the left and then the right button over its content at {content:?}, with the left released first and the pointer moved outside {frame:?} before the right release, must receive both presses and both releases"
    );
}

#[test]
fn cursor_leaves_the_resize_shape_when_the_resize_ends_with_a_button_held() {
    if !is_inside_fixture_theme(
        "cursor_leaves_the_resize_shape_when_the_resize_ends_with_a_button_held",
    ) {
        return;
    }
    let running = start_cursor_compositor("resize-held-cursor").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let _window = client
        .open_window(&request(CONTENT))
        .expect("open the window");
    let frame = frame_of(&running, TITLE).expect("read the window frame");
    let press = right_of(frame);
    let dragged = (press.0 + SMALL_DRAG, press.1);
    let desktop_point = (dragged.0 + BEYOND_DRAG, press.1);
    running
        .move_pointer_to(f64::from(press.0), f64::from(press.1))
        .expect("move beside the right edge");
    running
        .press_pointer_button(LEFT_BUTTON)
        .expect("press the left button");
    running
        .move_pointer_to(f64::from(dragged.0), f64::from(dragged.1))
        .expect("drag to the right");
    running
        .press_pointer_button(RIGHT_BUTTON)
        .expect("press the right button");
    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the left button");
    let shape = cursor_at(&running, desktop_point);
    running
        .release_pointer_button(RIGHT_BUTTON)
        .expect("release the right button");

    assert_eq!(
        shape,
        Some(ARROW_COLOUR),
        "after a right-edge resize of {frame:?} ended with the left button while the right button was still held, the pointer over the desktop at {desktop_point:?} must show the default cursor, not ew-resize"
    );
}
