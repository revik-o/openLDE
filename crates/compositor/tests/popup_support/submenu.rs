use openlde_compositor::{CapturedFrame, RunningCompositor};
use openlde_end_to_end_testing::{
    Anchor, Colour, Gravity, PopupRequest, Rectangle as RelativeRectangle, TestPopup,
};
use openlde_window_management::Rectangle as OutputRectangle;

use super::{MENU_ORIGIN, OUTPUT_HEIGHT, flipping_request, relative};

pub const SUBMENU_COLOUR: [u8; 4] = [20, 200, 90, 255];
const SHADOW_WIDTH: u32 = 10;
const MENU_SURFACE_SIZE: (u32, u32) = (100, 220);
const MENU_GEOMETRY_SIZE: (u32, u32) = (80, 200);
const FLIPPING_SIZE: (u32, u32) = (50, 100);
const ANCHOR_HEIGHT: i32 = 20;
const OVERFLOW: i32 = 5;

type ConfiguredPair = [Option<RelativeRectangle>; 2];

pub fn shadowed_tall_menu() -> PopupRequest {
    let (width, height) = MENU_SURFACE_SIZE;
    PopupRequest::builder()
        .anchor_rectangle(relative((20, 10), (40, 20)))
        .size(width, height)
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .window_geometry(relative((SHADOW_WIDTH, SHADOW_WIDTH), MENU_GEOMETRY_SIZE))
        .build()
}

fn submenu_request() -> PopupRequest {
    PopupRequest::builder()
        .anchor_rectangle(relative((30, 10), (20, 20)))
        .size(50, 40)
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .colour(Colour::opaque(20, 200, 90))
        .build()
}

pub fn flipping_submenu(parent: OutputRectangle) -> Option<(PopupRequest, RelativeRectangle)> {
    let submenu_height = i32::try_from(FLIPPING_SIZE.1).ok()?;
    let geometry_height = i32::try_from(MENU_GEOMETRY_SIZE.1).ok()?;
    let menu_top = parent.y + i32::try_from(MENU_ORIGIN.1).ok()?;
    let anchor_top = OUTPUT_HEIGHT + OVERFLOW - menu_top - ANCHOR_HEIGHT - submenu_height;
    (anchor_top >= submenu_height && anchor_top + ANCHOR_HEIGHT <= geometry_height).then_some(())?;
    let anchor = relative(
        (20, u32::try_from(anchor_top).ok()?),
        (20, ANCHOR_HEIGHT.unsigned_abs()),
    );
    let request = flipping_request(anchor, FLIPPING_SIZE);
    let flipped = relative(
        (20, u32::try_from(anchor_top - submenu_height).ok()?),
        FLIPPING_SIZE,
    );
    Some((request, flipped))
}

pub fn open_submenus(
    running: &RunningCompositor,
    menu: &TestPopup,
    flipping: &PopupRequest,
) -> Option<(CapturedFrame, ConfiguredPair)> {
    let submenu = menu.open_popup(&submenu_request());
    let frame = running.render_frame().ok()?;
    let flipping_popup = menu.open_popup(flipping);
    let configured = [submenu, flipping_popup].map(|popup| popup.ok()?.configured_rectangle());
    Some((frame, configured))
}
