use openlde_end_to_end_testing::{
    Anchor, Gravity, PointerEvent, PopupRequest, Rectangle as RelativeRectangle, TestPopup,
};

use crate::fullscreen_support::clicks::{LEFT_BUTTON, RIGHT_BUTTON, await_control_press, click_at};
use crate::fullscreen_support::oversized::{colours_at, move_to_the_smaller_output};
use crate::fullscreen_support::two_outputs::{
    SCALED_SCREEN, TwoOutputs, UNSCALED_SCREEN, open_screens,
};

const POPUP_COLOUR: [u8; 4] = [240, 200, 20, 255];
const SMALLER_NAME: &str = "TEST-2";
const INSIDE: (i32, i32) = (2400, 400);
const INSIDE_POPUP: (i32, i32) = (110, 330);
const ACROSS_POINTS: [(i32, i32); 3] = [(2012, 330), (2040, 330), (2047, 330)];
const CLICK_POINT: (i32, i32) = (2040, 330);

type Outcome = ([bool; 3], Vec<(i32, i32)>, Vec<PointerEvent>);

fn popup_request(left: u32, gravity: Gravity) -> PopupRequest {
    let anchor = RelativeRectangle {
        x: left,
        y: 300,
        width: 40,
        height: 20,
    };
    PopupRequest::builder()
        .anchor_rectangle(anchor)
        .size(80, 50)
        .anchor(Anchor::BottomLeft)
        .gravity(gravity)
        .build()
}

fn open_popup_on_the_larger_output(desktop: &mut TwoOutputs) -> Option<(TestPopup, bool)> {
    desktop.covering_after_asking_for(0)?;
    let popup = desktop
        .window
        .open_popup(&popup_request(100, Gravity::BottomRight))
        .ok()?;
    desktop.observe();
    let drawn = colours_at(desktop, &[INSIDE_POPUP])? == [Some(POPUP_COLOUR)];
    popup
        .reposition(&popup_request(20, Gravity::BottomLeft))
        .ok()?;
    desktop.observe();
    Some((popup, drawn))
}

pub fn popup_left_across_the_boundary() -> Option<Outcome> {
    let mut desktop = open_screens([SCALED_SCREEN, UNSCALED_SCREEN])?;
    let (popup, drawn) = open_popup_on_the_larger_output(&mut desktop)?;
    let moved = move_to_the_smaller_output(&mut desktop, (1, SMALLER_NAME))?;
    let colours = colours_at(&desktop, &ACROSS_POINTS)?;
    let spilled = ACROSS_POINTS
        .into_iter()
        .zip(colours)
        .filter(|&(_, colour)| colour == Some(POPUP_COLOUR))
        .map(|(point, _)| point)
        .collect();
    click_at(&desktop.running, CLICK_POINT, LEFT_BUTTON)?;
    desktop.observe();
    click_at(&desktop.running, INSIDE, RIGHT_BUTTON)?;
    let control = await_control_press(&mut desktop.client, &[&desktop.window])?;
    Some(([drawn, moved, control], spilled, popup.pointer_events()))
}
