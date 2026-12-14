use openlde_end_to_end_testing::{
    Colour, DecorationPreference, Rectangle as GeometryRectangle, SharedMemoryBuffer,
    TestClientError, TestSurface,
};
use openlde_window_management::Rectangle;

use super::{OPAQUE_FILL, ShadowDesktop, is_bare, is_shadowed, start_desktop};

const TITLE: &str = "Viewport shadow";
const SURFACE_SIZE: (u32, u32) = (200, 120);
const SMALL_BUFFER: (u32, u32) = (50, 30);
const LARGE_BUFFER: (u32, u32) = (400, 240);

type Geometry = (u32, u32, u32, u32);

#[derive(Clone, Copy)]
enum Expected {
    Shadow,
    Bare,
}

fn show(
    desktop: &mut ShadowDesktop,
    surface: &TestSurface,
    (width, height): (u32, u32),
) -> Result<(), TestClientError> {
    surface.set_viewport_destination(SURFACE_SIZE)?;
    let buffer = SharedMemoryBuffer::builder()
        .width(width)
        .height(height)
        .colour(Colour::opaque(32, 96, 160))
        .build()?;
    let mut session = desktop.client.surface_session()?;
    session.commit_buffer(surface, &buffer)?;
    session.roundtrip()
}

fn matches_expectation(
    (x, y, width, height): Geometry,
    buffer: (u32, u32),
    expected: Expected,
) -> Result<bool, String> {
    let mut desktop = start_desktop().ok_or("no headless compositor")?;
    let geometry = GeometryRectangle::builder()
        .x(x)
        .y(y)
        .width(width)
        .height(height)
        .build();
    let appearance = (
        DecorationPreference::ClientSide,
        Some(geometry),
        OPAQUE_FILL,
    );
    let window = desktop
        .open_window(TITLE, appearance)
        .ok_or("the window did not open")?;
    show(&mut desktop, &window.surface(), buffer).map_err(|error| format!("{error:?}"))?;
    let origin = desktop.frame(TITLE).ok_or("the window has no frame")?;
    let surface_area = Rectangle::builder()
        .x(origin.x)
        .y(origin.y)
        .width(SURFACE_SIZE.0.cast_signed())
        .height(SURFACE_SIZE.1.cast_signed())
        .build();
    let capture = desktop.capture().ok_or("no capture")?;
    Ok(match expected {
        Expected::Shadow => is_shadowed(&capture, surface_area),
        Expected::Bare => is_bare(&capture, surface_area),
    })
}

pub fn viewport_shadows() -> Result<[bool; 4], String> {
    let filled = (0, 0, 200, 120);
    Ok([
        matches_expectation(filled, SMALL_BUFFER, Expected::Shadow)?,
        matches_expectation(filled, LARGE_BUFFER, Expected::Shadow)?,
        matches_expectation((20, 20, 160, 80), SMALL_BUFFER, Expected::Bare)?,
        matches_expectation((0, 0, 160, 80), SMALL_BUFFER, Expected::Bare)?,
    ])
}
