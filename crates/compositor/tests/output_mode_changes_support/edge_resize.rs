use openlde_end_to_end_testing::{ResizeEdge, TestClient, TestWindow};
use openlde_window_management::Rectangle;

use crate::temporary_compositor::TemporaryCompositor;
use crate::window_driver::{LEFT_BUTTON, settle};

pub type Resized = (bool, Option<(i32, i32)>, Option<Rectangle>);

type Drag = (ResizeEdge, (i32, i32), (u32, u32));

pub fn kept_across_shift(under_way: Rectangle, size: (i32, i32), shift: i32) -> (Resized, Resized) {
    let moved = Rectangle {
        x: under_way.x + shift,
        ..under_way
    };
    (
        (true, Some(size), Some(under_way)),
        (false, Some(size), Some(moved)),
    )
}

fn drag_edge(
    running: &TemporaryCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    (frame, edge, distance): (Rectangle, ResizeEdge, (i32, i32)),
) -> Option<()> {
    let x = f64::from(frame.x + frame.width / 2);
    let y = f64::from(frame.y + frame.height / 2);
    running.move_pointer_to(x, y).ok()?;
    running.press_pointer_button(LEFT_BUTTON).ok()?;
    settle(client)?;
    let serial = client.latest_press_serial();
    client.request_resize((window, serial), edge).ok()?;
    running
        .move_pointer_to(x + f64::from(distance.0), y + f64::from(distance.1))
        .ok()
}

pub fn resized(
    running: &TemporaryCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    title: &str,
) -> Option<Resized> {
    settle(client)?;
    Some((
        window.is_configured_resizing(),
        window.latest_configure_size(),
        running.window_frame(title).ok()?,
    ))
}

pub fn resize_across_primary_change(
    running: &TemporaryCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    (title, (edge, distance, primary)): (&str, Drag),
) -> Option<(Resized, Resized)> {
    let frame = running.window_frame(title).ok()??;
    drag_edge(running, (client, window), (frame, edge, distance))?;
    let under_way = resized(running, (client, window), title)?;
    running.resize_host(primary.0, primary.1).ok()?;
    settle(client)?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    Some((under_way, resized(running, (client, window), title)?))
}
