use openlde_end_to_end_testing::ResizeEdge;

use super::Covering;
use super::two_outputs::{TITLE, TwoOutputs, open_two_outputs, output_area};
use crate::maximize_support::bar_height;

const LEFT_BUTTON: u32 = 0x110;
const INSET: i32 = 20;
const INTO_SECOND_OUTPUT: i32 = 100;

#[derive(Clone, Copy)]
pub enum DragRequest {
    Move,
    Resize,
}

type HeldPress = (bool, Covering, Covering);

fn press_serial(desktop: &mut TwoOutputs, (x, y): (i32, i32)) -> Option<(u32, u32)> {
    let earlier = desktop.client.latest_press_serial();
    desktop
        .running
        .move_pointer_to(f64::from(x), f64::from(y))
        .ok()?;
    desktop.running.press_pointer_button(LEFT_BUTTON).ok()?;
    desktop.observe();
    Some((earlier, desktop.client.latest_press_serial()))
}

fn send_request(desktop: &mut TwoOutputs, (request, serial): (DragRequest, u32)) -> Option<()> {
    let window = &desktop.window;
    match request {
        DragRequest::Move => desktop.client.request_move(window, serial),
        DragRequest::Resize => desktop
            .client
            .request_resize((window, serial), ResizeEdge::BottomRight),
    }
    .ok()
}

pub fn held_press(request: DragRequest, fullscreen: bool) -> Option<HeldPress> {
    let mut desktop = open_two_outputs()?;
    let floating = desktop.running.window_frame(TITLE).ok()??;
    let point = (floating.x + INSET, floating.y + bar_height() + INSET);
    if fullscreen {
        desktop.covering_after_asking_for(0)?;
    }
    let before = desktop.observe().1;
    let (earlier, serial) = press_serial(&mut desktop, point)?;
    send_request(&mut desktop, (request, serial))?;
    let second = output_area(1)?;
    desktop
        .running
        .move_pointer_to(f64::from(second.x + INTO_SECOND_OUTPUT), f64::from(point.1))
        .ok()?;
    let after = desktop.observe().1;
    desktop.running.release_pointer_button(LEFT_BUTTON).ok()?;
    Some((serial != earlier, before, after))
}
