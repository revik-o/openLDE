use openlde_end_to_end_testing::ResizeEdge;
use openlde_window_management::Rectangle;

use super::{Covering, enter_fullscreen, observe};
use crate::maximize_support::{MaximizeDesktop, bar_height, open_maximize_desktop};

const LEFT_BUTTON: u32 = 0x110;
const INSET: i32 = 20;
const TRAVEL: i32 = 40;

#[derive(Clone, Copy)]
enum DragRequest {
    Move,
    Resize,
}

fn press_serial(desktop: &mut MaximizeDesktop, (x, y): (i32, i32)) -> Option<u32> {
    desktop
        .running
        .move_pointer_to(f64::from(x), f64::from(y))
        .ok()?;
    desktop.running.press_pointer_button(LEFT_BUTTON).ok()?;
    desktop.settled();
    Some(desktop.client.latest_press_serial())
}

fn send_request(
    desktop: &mut MaximizeDesktop,
    (request, serial): (DragRequest, u32),
) -> Option<()> {
    let window = &desktop.window;
    match request {
        DragRequest::Move => desktop.client.request_move(window, serial),
        DragRequest::Resize => desktop
            .client
            .request_resize((window, serial), ResizeEdge::BottomRight),
    }
    .ok()
}

fn dragged_while_held(
    desktop: &mut MaximizeDesktop,
    (request, (x, y)): (DragRequest, (i32, i32)),
) -> Option<Covering> {
    let serial = press_serial(desktop, (x, y))?;
    send_request(desktop, (request, serial))?;
    desktop
        .running
        .move_pointer_to(f64::from(x + TRAVEL), f64::from(y + TRAVEL))
        .ok()?;
    let seen = observe(desktop).1;
    desktop.running.release_pointer_button(LEFT_BUTTON).ok()?;
    Some(seen)
}

pub fn fullscreen_after_requests() -> Option<(Rectangle, [Covering; 3])> {
    let mut desktop = open_maximize_desktop()?;
    let floating = desktop.frame()?;
    let point = (floating.x + INSET, floating.y + bar_height() + INSET);
    let output = enter_fullscreen(&mut desktop)?;
    let entered = observe(&mut desktop).1;
    let moved = dragged_while_held(&mut desktop, (DragRequest::Move, point))?;
    let resized = dragged_while_held(&mut desktop, (DragRequest::Resize, point))?;
    Some((output, [entered, moved, resized]))
}
