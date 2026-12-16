use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, CursorShape, DecorationPreference, OPEN_WINDOW_DEADLINE, ResizeEdge, TestClient,
    TestWindow, WindowRequest,
};
use openlde_window_management::Rectangle;

use crate::enter_count_support::enter_count;
use crate::title_bar_actions_support::{
    DRAG_DOWN, DRAG_RIGHT, TitleBarDesktop, content_point, dispatch_until, frame_of, poll_until,
};

pub const CONTENT: (i32, i32) = (200, 120);
const OUTSIDE_EDGE: i32 = 4;
const LEFT_BUTTON: u32 = 0x110;
const POLL_INTERVAL: Duration = Duration::from_millis(5);

type Pair = (i32, i32);

pub fn right_of(frame: Rectangle) -> (i32, i32) {
    (
        frame.x + frame.width + OUTSIDE_EDGE,
        frame.y + frame.height / 2,
    )
}

pub fn top_left_of(frame: Rectangle) -> (i32, i32) {
    (frame.x - OUTSIDE_EDGE, frame.y - OUTSIDE_EDGE)
}

pub fn bottom_right_of(frame: Rectangle) -> (i32, i32) {
    (
        frame.x + frame.width + OUTSIDE_EDGE,
        frame.y + frame.height + OUTSIDE_EDGE,
    )
}

pub fn grown(frame: Rectangle) -> Rectangle {
    let wider = widened(frame, DRAG_RIGHT);
    Rectangle {
        height: wider.height + DRAG_DOWN,
        ..wider
    }
}

pub fn widened(frame: Rectangle, added: i32) -> Rectangle {
    Rectangle {
        width: frame.width + added,
        ..frame
    }
}

pub fn grown_up_left(frame: Rectangle) -> Rectangle {
    Rectangle {
        x: frame.x - DRAG_RIGHT,
        y: frame.y - DRAG_DOWN,
        ..grown(frame)
    }
}

pub fn request((width, height): (i32, i32)) -> WindowRequest {
    WindowRequest::builder()
        .title("Resized")
        .application_identifier("org.openlde.Resize")
        .width(width.cast_unsigned())
        .height(height.cast_unsigned())
        .colour(Colour::opaque(90, 60, 30))
        .decoration(DecorationPreference::ServerSide)
        .build()
}

pub fn configures(client: &mut TestClient, window: &TestWindow, size: (i32, i32)) -> bool {
    dispatch_until(client, || window.latest_configure_size() == Some(size))
}

pub fn drag_until_configured(
    desktop: &mut TitleBarDesktop,
    (window, size): (&TestWindow, (i32, i32)),
    (press, end): (Pair, Pair),
) -> Option<Pair> {
    desktop.press_at(press).ok()?;
    desktop.move_pointer(end).ok()?;
    configures(&mut desktop.client, window, size);
    let configured = window.latest_configure_size();
    desktop.release_at(end).ok()?;
    configured
}

pub fn frame_after_commit(
    desktop: &mut TitleBarDesktop,
    title: &str,
    expected: Rectangle,
) -> Option<Rectangle> {
    poll_until(
        || {
            desktop.client.dispatch_pending().ok()?;
            frame_of(&desktop.running, title)
        },
        |frame| *frame == expected,
    )
}

pub fn settle(desktop: &mut TitleBarDesktop) -> Option<()> {
    (0..2).try_for_each(|_| {
        desktop.running.window_list_snapshot().ok()?;
        desktop.client.global_interfaces().ok()?;
        desktop.client.dispatch_pending().ok()
    })
}

pub fn release_without_motion(desktop: &TitleBarDesktop) -> Option<()> {
    desktop.running.release_pointer_button(LEFT_BUTTON).ok()
}

pub fn drag_and_release(desktop: &TitleBarDesktop, (press, end): (Pair, Pair)) -> Option<()> {
    desktop.press_at(press).ok()?;
    desktop.move_pointer(end).ok()?;
    release_without_motion(desktop)
}

pub fn hold_client_side_window(
    desktop: &mut TitleBarDesktop,
    title: &str,
) -> Option<(TestWindow, Rectangle, Pair, u32)> {
    let window = desktop
        .open_decorated_window(title, DecorationPreference::ClientSide)
        .ok()?;
    let frame = frame_of(&desktop.running, title)?;
    let press = content_point(frame);
    let serial = desktop.hold_at(&window, press)?;
    Some((window, frame, press, serial))
}

pub fn request_resize_and_drag(
    desktop: &mut TitleBarDesktop,
    (window, serial): (&TestWindow, u32),
    held: (i32, i32),
) -> Option<()> {
    desktop
        .client
        .request_resize((window, serial), ResizeEdge::BottomRight)
        .ok()?;
    desktop.drag_held_from(held).ok()?;
    settle(desktop)
}

pub fn limit_size(
    desktop: &mut TitleBarDesktop,
    window: &TestWindow,
    (minimum, maximum): (Pair, Pair),
) -> Option<()> {
    window.set_minimum_size(minimum);
    window.set_maximum_size(maximum);
    settle(desktop)
}

pub fn pixel_at_pointer(running: &RunningCompositor, (x, y): (i32, i32)) -> Option<[u8; 4]> {
    running
        .render_frame()
        .ok()?
        .pixel_at(u32::try_from(x).ok()?, u32::try_from(y).ok()?)
}

pub fn cursor_at(running: &RunningCompositor, point: (i32, i32)) -> Option<[u8; 4]> {
    running
        .move_pointer_to(f64::from(point.0), f64::from(point.1))
        .ok()?;
    pixel_at_pointer(running, point)
}

fn wait_for_enter(client: &mut TestClient, window: &TestWindow, earlier: usize) -> Option<()> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    while enter_count(window) <= earlier && Instant::now() < deadline {
        client.dispatch_pending().ok()?;
        sleep(POLL_INTERVAL);
    }
    Some(())
}

pub fn client_cursor_at(
    running: &RunningCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    point: (i32, i32),
) -> Option<[u8; 4]> {
    client.dispatch_pending().ok()?;
    let earlier = enter_count(window);
    running
        .move_pointer_to(f64::from(point.0), f64::from(point.1))
        .ok()?;
    wait_for_enter(client, window, earlier)?;
    client.set_cursor_shape(CursorShape::Text).ok()?;
    pixel_at_pointer(running, point)
}
