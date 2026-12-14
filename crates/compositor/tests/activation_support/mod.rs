use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{DecorationPreference, TestClient, TestWindow};
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

use crate::decorations_support::area_pixels;
use crate::support::start_compositor;
use crate::temporary_compositor::TemporaryCompositor;
use crate::title_bar_findings_support::{TITLE_BAR_HEIGHT, frame_of};
use crate::window_request;

pub const LOWER: &str = "Hill";
pub const UPPER: &str = "Hall";
pub const ACTIVE_INKS: BarInks = [Some([232, 236, 243, 255]), Some([232, 236, 243, 255])];
pub const INACTIVE_INKS: BarInks = [Some([163, 173, 189, 255]), Some([180, 189, 204, 255])];
const LEFT_BUTTON: u32 = 0x110;
const DRAG_RIGHT: i32 = 250;
const AWAY: (i32, i32) = (1, 1);

pub type BarInks = [Option<[u8; 4]>; 2];
type Desktop = (TemporaryCompositor, TestClient, [TestWindow; 2]);

fn move_to(running: &RunningCompositor, (x, y): (i32, i32)) -> Result<(), CompositorError> {
    running.move_pointer_to(f64::from(x), f64::from(y))
}

fn drag_title_bar(running: &RunningCompositor, title: &str, distance: i32) -> Option<()> {
    let frame = frame_of(running, title)?;
    let (x, y) = (frame.x + 20, frame.y + TITLE_BAR_HEIGHT / 2);
    move_to(running, (x, y)).ok()?;
    running.press_pointer_button(LEFT_BUTTON).ok()?;
    move_to(running, (x + distance, y)).ok()?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    move_to(running, AWAY).ok()
}

pub fn click_title_bar(running: &RunningCompositor, title: &str) -> Option<()> {
    drag_title_bar(running, title, 0)
}

fn apart(lower: Rectangle, upper: Rectangle) -> bool {
    lower.x + lower.width <= upper.x
}

pub fn two_windows_apart(name: &str) -> Option<Desktop> {
    let running = start_compositor(name).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let mut open = |title| {
        client
            .open_window(&window_request(title, DecorationPreference::ServerSide))
            .ok()
    };
    let windows = [open(LOWER)?, open(UPPER)?];
    drag_title_bar(&running, UPPER, DRAG_RIGHT)?;
    apart(frame_of(&running, LOWER)?, frame_of(&running, UPPER)?)
        .then_some((running, client, windows))
}

fn brightest_ink(
    running: &RunningCompositor,
    frame: Rectangle,
    (left, top, width, height): (i32, i32, u32, u32),
) -> Option<[u8; 4]> {
    let capture = running.render_frame().ok()?;
    area_pixels((frame.x + left, frame.y + top, width, height))
        .into_iter()
        .filter_map(|(x, y)| capture.pixel_at(x, y))
        .max_by_key(|[red, green, blue, _]| u32::from(*red) + u32::from(*green) + u32::from(*blue))
}

pub fn title_and_glyph_inks(running: &RunningCompositor, title: &str) -> Option<BarInks> {
    let frame = frame_of(running, title)?;
    let layout = TitleBarLayout::builder()
        .window_width(frame.width.cast_unsigned())
        .tokens(TitleBarTokens::for_scheme(ColourScheme::DEFAULT))
        .build();
    let glyph = layout.button_bounds(TitleBarPart::Maximize)?;
    Some([
        brightest_ink(running, frame, layout.title_bounds()),
        brightest_ink(running, frame, glyph),
    ])
}
