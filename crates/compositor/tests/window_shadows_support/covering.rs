use openlde_window_management::Rectangle;

use super::{
    BACKGROUND_COLOUR, Side, WINDOW_HEIGHT, WINDOW_WIDTH, is_shadowed, outside, pixel,
    start_desktop,
};

const FULLSCREEN_BACKING: [u8; 4] = [0, 0, 0, 255];
const TITLE: &str = "Shadowed";

#[derive(Clone, Copy)]
pub enum CoveringState {
    Maximized,
    Fullscreen,
}

fn committed_buffer(state: CoveringState, (area, bar): (Rectangle, i32)) -> Rectangle {
    let (width, height) = (WINDOW_WIDTH.cast_signed(), WINDOW_HEIGHT.cast_signed());
    let (x, y) = match state {
        CoveringState::Maximized => (area.x, area.y + bar),
        CoveringState::Fullscreen => (
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
        ),
    };
    Rectangle::builder()
        .x(x)
        .y(y)
        .width(width)
        .height(height)
        .build()
}

fn behind_covering_window(state: CoveringState) -> [u8; 4] {
    match state {
        CoveringState::Maximized => BACKGROUND_COLOUR,
        CoveringState::Fullscreen => FULLSCREEN_BACKING,
    }
}

pub fn shadow_before_and_after(state: CoveringState) -> Option<(bool, bool)> {
    let mut desktop = start_desktop()?;
    let window = desktop.open_decorated(TITLE)?;
    let floating = desktop.frame(TITLE)?;
    let bar = floating.height - WINDOW_HEIGHT.cast_signed();
    let before = is_shadowed(&desktop.capture()?, floating);
    match state {
        CoveringState::Maximized => desktop.client.request_maximize(&window),
        CoveringState::Fullscreen => desktop.client.request_fullscreen(&window),
    }
    .ok()?;
    desktop
        .client
        .commit_window_size(&window, (WINDOW_WIDTH, WINDOW_HEIGHT))
        .ok()?;
    let area = desktop.frame(TITLE)?;
    let capture = desktop.capture()?;
    let buffer = committed_buffer(state, (area, bar));
    let expected = Some(behind_covering_window(state));
    let uniform = [Side::Below, Side::Right]
        .into_iter()
        .all(|side| pixel(&capture, outside(buffer, side, 2)) == expected);
    Some((before, uniform))
}
