use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Anchor, ConstraintAdjustment, Gravity, PointerEvent, PopupRequest,
    Rectangle as RelativeRectangle, TestClient, TestClientError, TestPopup, TestWindow,
};
use openlde_window_management::Rectangle as OutputRectangle;

use super::{OUTPUT_HEIGHT, dispatch_while, open_parent_with_geometry, relative};

const SHADOW_WIDTH: u32 = 20;
const SHADOWED_SIZE: (u32, u32) = (240, 420);
const SHADOWED_GEOMETRY_SIZE: (u32, u32) = (200, 380);
const FLIP_MENU_SIZE: (u32, u32) = (100, 100);
const ANCHOR_HEIGHT: i32 = 20;
const EDGE_MARGIN: i32 = 10;

pub fn open_shadowed_parent(client: &mut TestClient) -> Result<TestWindow, TestClientError> {
    open_parent_with_geometry(client, SHADOWED_SIZE, Some(shadowed_inset()))
}

pub fn shadowed_inset() -> RelativeRectangle {
    relative((SHADOW_WIDTH, SHADOW_WIDTH), SHADOWED_GEOMETRY_SIZE)
}

pub fn menu_request(grab: bool) -> PopupRequest {
    PopupRequest::builder()
        .anchor_rectangle(relative((20, 10), (40, 20)))
        .size(80, 50)
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .grab(grab)
        .build()
}

pub fn moved_menu() -> PopupRequest {
    PopupRequest::builder()
        .anchor_rectangle(relative((60, 40), (40, 20)))
        .size(80, 50)
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .build()
}

pub fn flipping_request(anchor: RelativeRectangle, (width, height): (u32, u32)) -> PopupRequest {
    PopupRequest::builder()
        .anchor_rectangle(anchor)
        .size(width, height)
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .constraint_adjustment(ConstraintAdjustment::FlipY)
        .build()
}

pub fn flipping_menu(surface: OutputRectangle) -> Option<(PopupRequest, RelativeRectangle)> {
    let menu_height = i32::try_from(FLIP_MENU_SIZE.1).ok()?;
    let geometry_height = i32::try_from(SHADOWED_GEOMETRY_SIZE.1).ok()?;
    let anchor_top = OUTPUT_HEIGHT - EDGE_MARGIN - surface.y - ANCHOR_HEIGHT - menu_height;
    (anchor_top >= menu_height && anchor_top + ANCHOR_HEIGHT <= geometry_height).then_some(())?;
    let anchor = relative(
        (10, u32::try_from(anchor_top).ok()?),
        (40, ANCHOR_HEIGHT.unsigned_abs()),
    );
    let request = flipping_request(anchor, FLIP_MENU_SIZE);
    let flipped = relative(
        (10, u32::try_from(anchor_top - menu_height).ok()?),
        FLIP_MENU_SIZE,
    );
    Some((request, flipped))
}

pub fn hover_popup(
    running: &RunningCompositor,
    client: &mut TestClient,
    (popup, area): (&TestPopup, OutputRectangle),
) -> Result<(), TestClientError> {
    [(5, 7), (9, 11)].into_iter().try_for_each(|(x, y)| {
        running
            .move_pointer_to(f64::from(area.x + x), f64::from(area.y + y))
            .map_err(|_| TestClientError::InvalidDimensions)
    })?;
    dispatch_while(client, || {
        !popup
            .pointer_events()
            .contains(&PointerEvent::Motion { x: 9.0, y: 11.0 })
    })
}
