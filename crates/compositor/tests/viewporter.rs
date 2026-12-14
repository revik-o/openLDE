use std::fmt::Debug;

use openlde_compositor::CapturedFrame;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, Rectangle as GeometryRectangle, SharedMemoryBuffer, TestClient,
    TestClientError, TestSurface, TestWindow, WindowRequest,
};
use openlde_window_management::Rectangle;

mod background_support;

use background_support::start_on_background;

const TITLE: &str = "Viewport";
const BACKGROUND_COLOUR: [u8; 4] = [220, 220, 220, 255];
const INITIAL_SIZE: (u32, u32) = (60, 40);
const INITIAL_COLOUR: [u8; 4] = [32, 96, 160, 255];
const BUFFER_SIZE: (u32, u32) = (50, 25);
const CORNER: u32 = 8;
const BASE_COLOUR: [u8; 4] = [60, 60, 60, 255];
const TOP_LEFT: [u8; 4] = [200, 30, 40, 255];
const TOP_RIGHT: [u8; 4] = [30, 180, 50, 255];
const BOTTOM_LEFT: [u8; 4] = [40, 50, 210, 255];
const BOTTOM_RIGHT: [u8; 4] = [210, 180, 20, 255];
const SINGLE_COLOUR: [u8; 4] = [180, 40, 140, 255];
const SECOND_TITLE: &str = "Second";
const OVERSIZED: u32 = i32::MAX.cast_unsigned();
const LARGEST_SIDE: i32 = 16_384;

type Painting = fn(&TestClient, &TestSurface) -> Result<(), TestClientError>;
type Shown = (CapturedFrame, Rectangle);

fn report(error: impl Debug) -> String {
    format!("{error:?}")
}

fn colour_of([red, green, blue, _]: [u8; 4]) -> Colour {
    Colour::opaque(red, green, blue)
}

fn open(
    client: &mut TestClient,
    (title, decoration): (&str, DecorationPreference),
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Viewport")
        .width(INITIAL_SIZE.0)
        .height(INITIAL_SIZE.1)
        .colour(colour_of(INITIAL_COLOUR))
        .opaque_buffer(true)
        .decoration(decoration)
        .build();
    client.open_window(&request)
}

fn present(
    client: &TestClient,
    surface: &TestSurface,
    (destination, paint): ((u32, u32), Painting),
) -> Result<(), TestClientError> {
    surface.set_viewport_destination(destination)?;
    paint(client, surface)?;
    surface.commit();
    client.surface_session()?.roundtrip()
}

fn show(destination: (u32, u32), paint: Painting) -> Result<Shown, String> {
    let (mut client, running, _runtime_directory) =
        start_on_background("openlde-viewport-test-", BACKGROUND_COLOUR)
            .ok_or("no headless compositor")?;
    let window = open(&mut client, (TITLE, DecorationPreference::ClientSide)).map_err(report)?;
    present(&client, &window.surface(), (destination, paint)).map_err(report)?;
    let frame = running.window_frame(TITLE).map_err(report)?;
    let capture = running.render_frame().map_err(report)?;
    Ok((capture, frame.ok_or("the window has no frame")?))
}

fn corner_block(x: u32, y: u32) -> GeometryRectangle {
    GeometryRectangle::builder()
        .x(x)
        .y(y)
        .width(CORNER)
        .height(CORNER)
        .build()
}

fn paint_corners(client: &TestClient, surface: &TestSurface) -> Result<(), TestClientError> {
    let (width, height) = BUFFER_SIZE;
    let buffer = SharedMemoryBuffer::builder()
        .width(width)
        .height(height)
        .colour(colour_of(BASE_COLOUR))
        .build()?;
    let (right, bottom) = (width - CORNER, height - CORNER);
    [
        (corner_block(0, 0), TOP_LEFT),
        (corner_block(right, 0), TOP_RIGHT),
        (corner_block(0, bottom), BOTTOM_LEFT),
        (corner_block(right, bottom), BOTTOM_RIGHT),
    ]
    .into_iter()
    .try_for_each(|(area, colour)| buffer.fill(area, colour_of(colour)))?;
    client.surface_session()?.commit_buffer(surface, &buffer)
}

fn paint_single_pixel(client: &TestClient, surface: &TestSurface) -> Result<(), TestClientError> {
    client.attach_single_pixel_buffer(surface, colour_of(SINGLE_COLOUR))
}

fn colour_at(
    capture: &CapturedFrame,
    area: Rectangle,
    (right, down): (i32, i32),
) -> Option<[u8; 4]> {
    let x = u32::try_from(area.x + right).ok()?;
    let y = u32::try_from(area.y + down).ok()?;
    capture.pixel_at(x, y)
}

type CornerView = ((i32, i32), [Option<[u8; 4]>; 7], [bool; 4]);

fn corner_view((capture, frame): Shown) -> CornerView {
    let painted = [
        BASE_COLOUR,
        TOP_LEFT,
        TOP_RIGHT,
        BOTTOM_LEFT,
        BOTTOM_RIGHT,
        INITIAL_COLOUR,
    ];
    let inside = [
        (4, 4),
        (195, 4),
        (4, 95),
        (195, 95),
        (100, 50),
        (197, 50),
        (100, 97),
    ]
    .map(|point| colour_at(&capture, frame, point));
    let outside = [(-2, 50), (202, 50), (100, -2), (100, 102)].map(|point| {
        colour_at(&capture, frame, point).is_some_and(|colour| !painted.contains(&colour))
    });
    ((frame.width, frame.height), inside, outside)
}

#[test]
fn viewport_scales_buffer_to_destination_size() {
    let seen = show((200, 100), paint_corners).map(corner_view);

    let inside = [
        TOP_LEFT,
        TOP_RIGHT,
        BOTTOM_LEFT,
        BOTTOM_RIGHT,
        BASE_COLOUR,
        BASE_COLOUR,
        BASE_COLOUR,
    ]
    .map(Some);
    assert_eq!(
        seen,
        Ok(((200, 100), inside, [true; 4])),
        "(window size, colours at the top left, top right, bottom left, bottom right, centre, right edge and bottom edge of the 200x100 area, none of the buffer's colours just left, right, above and below it)"
    );
}

fn pixels_of(capture: &CapturedFrame, colour: [u8; 4]) -> usize {
    (0..capture.height())
        .flat_map(|y| (0..capture.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| capture.pixel_at(x, y) == Some(colour))
        .count()
}

fn pixels_of_inside(capture: &CapturedFrame, area: Rectangle, size: (i32, i32)) -> usize {
    (0..size.1)
        .flat_map(|down| (0..size.0).map(move |right| (right, down)))
        .filter(|&point| colour_at(capture, area, point) == Some(SINGLE_COLOUR))
        .count()
}

#[test]
fn single_pixel_buffer_fills_surface() {
    let seen = show((300, 150), paint_single_pixel).map(|(capture, frame)| {
        (
            pixels_of_inside(&capture, frame, (300, 150)),
            pixels_of(&capture, SINGLE_COLOUR),
        )
    });

    assert_eq!(
        seen,
        Ok((300 * 150, 300 * 150)),
        "(pixels of the single pixel colour inside the 300x150 area at the window's origin, pixels of that colour in the whole capture)"
    );
}

fn survive_oversized_viewport() -> Result<(i32, i32, bool), String> {
    let (mut client, running, _runtime_directory) =
        start_on_background("openlde-viewport-test-", BACKGROUND_COLOUR)
            .ok_or("no headless compositor")?;
    let window = open(&mut client, (TITLE, DecorationPreference::ServerSide)).map_err(report)?;
    let keep_buffer: Painting = |_, _| Ok(());
    let oversized = ((OVERSIZED, OVERSIZED), keep_buffer);
    present(&client, &window.surface(), oversized).map_err(report)?;
    running.render_frame().map_err(report)?;
    let frame = running.window_frame(TITLE).map_err(report)?;
    let frame = frame.ok_or("the window has no frame")?;
    let mut second = TestClient::connect(running.socket_path()).map_err(report)?;
    let second_request = (SECOND_TITLE, DecorationPreference::ClientSide);
    let _second_window = open(&mut second, second_request).map_err(report)?;
    let second_frame = running.window_frame(SECOND_TITLE).map_err(report)?;
    Ok((frame.width, frame.height, second_frame.is_some()))
}

#[test]
fn an_oversized_viewport_is_clamped_and_the_compositor_survives() {
    let seen = survive_oversized_viewport();

    assert_eq!(
        seen,
        Ok((LARGEST_SIDE, LARGEST_SIDE, true)),
        "(width and height of the decorated window's whole frame, title bar included, whether a second client's window was answered) after a commit with a 2147483647x2147483647 viewport destination"
    );
}
