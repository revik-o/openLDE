use bon::Builder;
use openlde_compositor::{CapturedFrame, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, Rectangle as GeometryRectangle, TestClient, TestWindow,
    WindowRequest,
};
use openlde_theme::{ColourScheme, Shadow, ShadowTokens};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

use crate::background_support::start_on_background;

mod corner;
mod covering;
mod side;
mod viewport;

pub use corner::{inside_bottom_corners, is_shadow_over_background, outermost_corners};
pub use covering::{CoveringState, shadow_before_and_after};
pub use side::{SIDES, Side, outside};
pub use viewport::viewport_shadows;

pub const BACKGROUND_COLOUR: [u8; 4] = [220, 220, 220, 255];
pub const WINDOW_WIDTH: u32 = 200;
pub const WINDOW_HEIGHT: u32 = 120;
pub const OPAQUE_FILL: (u8, bool) = (255, true);
pub const HALF_TRANSPARENT_FILL: (u8, bool) = (128, false);
const NEAR: i32 = 2;
const LEFT_BUTTON: u32 = 0x110;
const GRIP: (i32, i32) = (20, 14);

type Appearance = (DecorationPreference, Option<GeometryRectangle>, (u8, bool));

#[derive(Builder)]
pub struct ShadowDesktop {
    pub client: TestClient,
    pub running: RunningCompositor,
    _runtime_directory: TempDir,
}

pub fn focused_shadow() -> Shadow {
    ShadowTokens::for_scheme(ColourScheme::DEFAULT).focused()
}

pub fn unfocused_shadow() -> Shadow {
    ShadowTokens::for_scheme(ColourScheme::DEFAULT).unfocused()
}

pub fn start_desktop() -> Option<ShadowDesktop> {
    let (client, running, runtime_directory) =
        start_on_background("openlde-shadows-test-", BACKGROUND_COLOUR)?;
    Some(
        ShadowDesktop::builder()
            .client(client)
            .running(running)
            .runtime_directory(runtime_directory)
            .build(),
    )
}

pub fn pixel(capture: &CapturedFrame, (x, y): (i32, i32)) -> Option<[u8; 4]> {
    capture.pixel_at(u32::try_from(x).ok()?, u32::try_from(y).ok()?)
}

pub fn darkness(capture: &CapturedFrame, point: (i32, i32)) -> Option<i32> {
    let brightness = |colour: [u8; 4]| {
        colour
            .iter()
            .take(3)
            .map(|&channel| i32::from(channel))
            .sum::<i32>()
    };
    Some(brightness(BACKGROUND_COLOUR) - brightness(pixel(capture, point)?))
}

pub fn near_darkness(capture: &CapturedFrame, area: Rectangle) -> Option<[i32; 4]> {
    let [above, below, left, right] =
        SIDES.map(|side| darkness(capture, outside(area, side, NEAR)));
    Some([above?, below?, left?, right?])
}

pub fn is_shadowed(capture: &CapturedFrame, area: Rectangle) -> bool {
    near_darkness(capture, area).is_some_and(|sides| sides.iter().all(|&value| value > 0))
}

pub fn is_bare(capture: &CapturedFrame, area: Rectangle) -> bool {
    near_darkness(capture, area) == Some([0; 4])
}

pub fn reach(shadow: Shadow, area: Rectangle) -> Rectangle {
    let blur = shadow.blur_radius().cast_signed() + NEAR;
    let (horizontal, vertical) = shadow.offset();
    Rectangle::builder()
        .x(area.x - blur - horizontal.abs())
        .y(area.y - blur)
        .width(area.width + 2 * (blur + horizontal.abs()))
        .height(area.height + 2 * blur + vertical.abs())
        .build()
}

pub fn all_background(capture: &CapturedFrame, area: Rectangle) -> bool {
    (area.y..area.y + area.height).all(|y| {
        (area.x..area.x + area.width).all(|x| pixel(capture, (x, y)) == Some(BACKGROUND_COLOUR))
    })
}

impl ShadowDesktop {
    pub fn open_window(
        &mut self,
        title: &str,
        (decoration, window_geometry, (alpha, opaque_buffer)): Appearance,
    ) -> Option<TestWindow> {
        let request = WindowRequest::builder()
            .title(title)
            .application_identifier("org.openlde.Shadows")
            .width(WINDOW_WIDTH)
            .height(WINDOW_HEIGHT)
            .colour(Colour::opaque(32, 96, 160).with_alpha(alpha))
            .opaque_buffer(opaque_buffer)
            .decoration(decoration)
            .maybe_window_geometry(window_geometry)
            .build();
        self.client.open_window(&request).ok()
    }

    pub fn open_decorated(&mut self, title: &str) -> Option<TestWindow> {
        self.open_window(title, (DecorationPreference::ServerSide, None, OPAQUE_FILL))
    }

    pub fn frame(&self, title: &str) -> Option<Rectangle> {
        self.running.window_frame(title).ok()?
    }

    pub fn capture(&self) -> Option<CapturedFrame> {
        self.running.render_frame().ok()
    }

    pub fn drag_window(&self, title: &str, (right, down): (i32, i32)) -> Option<()> {
        let frame = self.frame(title)?;
        let (x, y) = (frame.x + GRIP.0, frame.y + GRIP.1);
        self.move_pointer((x, y))?;
        self.running.press_pointer_button(LEFT_BUTTON).ok()?;
        self.move_pointer((x + right, y + down))?;
        self.running.release_pointer_button(LEFT_BUTTON).ok()
    }

    pub fn move_pointer(&self, (x, y): (i32, i32)) -> Option<()> {
        self.running
            .move_pointer_to(f64::from(x), f64::from(y))
            .ok()
    }
}
