use bon::Builder;
use openlde_compositor::{CapturedFrame, RunningCompositor};
use openlde_end_to_end_testing::{DecorationPreference, TestClient};
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

use crate::decorations_support::{area_pixels, pixels_where, whole_frame_pixels, window_request};
use crate::support::start_compositor;

pub const WINDOW_WIDTH: i32 = 200;
pub const WINDOW_HEIGHT: i32 = 120;
pub const TITLE_BAR_HEIGHT: i32 = 28;
pub const BACKGROUND_COLOUR: [u8; 4] = [0, 0, 0, 255];
const SCHEMES: [ColourScheme; 2] = [ColourScheme::Light, ColourScheme::Dark];

pub fn content_geometry(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    let identifier = running
        .window_list_snapshot()
        .ok()?
        .into_iter()
        .find_map(|record| (record.title == title).then_some(record.identifier))?;
    running.window_geometry(identifier).ok().flatten()
}

pub fn frame_of(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    running.window_frame(title).ok()?
}

pub fn title_bar_colours() -> Vec<[u8; 4]> {
    SCHEMES
        .into_iter()
        .map(|scheme| TitleBarTokens::for_scheme(scheme).background())
        .map(|colour| [colour.red(), colour.green(), colour.blue(), colour.alpha()])
        .collect()
}

pub fn band_pixels(content: Rectangle, left: i32, width: i32) -> Vec<(u32, u32)> {
    area_pixels((
        left,
        content.y - TITLE_BAR_HEIGHT,
        width.cast_unsigned(),
        TITLE_BAR_HEIGHT.cast_unsigned(),
    ))
}

#[derive(Builder)]
pub struct Observed {
    pub content: Rectangle,
    pub frame: Option<Rectangle>,
    pub capture: CapturedFrame,
}

pub fn observe_window(
    name: &str,
    title: &str,
    preference: DecorationPreference,
) -> Option<Observed> {
    let running = start_compositor(name).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let _window = client
        .open_window(&window_request(title, preference))
        .ok()?;
    Some(
        Observed::builder()
            .content(content_geometry(&running, title)?)
            .maybe_frame(frame_of(&running, title))
            .capture(running.render_frame().ok()?)
            .build(),
    )
}

pub fn expected_frame(content: Rectangle, bar_height: i32) -> Rectangle {
    Rectangle::builder()
        .x(content.x)
        .y(content.y - bar_height)
        .width(WINDOW_WIDTH)
        .height(WINDOW_HEIGHT + bar_height)
        .build()
}

pub fn layout_for(window_width: i32) -> TitleBarLayout {
    TitleBarLayout::builder()
        .window_width(window_width.cast_unsigned())
        .tokens(TitleBarTokens::for_scheme(ColourScheme::Light))
        .build()
}

pub fn close_button_pixels(layout: &TitleBarLayout, content: Rectangle) -> Vec<(u32, u32)> {
    layout
        .button_bounds(TitleBarPart::Close)
        .map(|(left, top, width, height)| {
            let top = top + content.y - TITLE_BAR_HEIGHT;
            (left + content.x, top, width, height)
        })
        .map(area_pixels)
        .unwrap_or_default()
}

pub fn title_bar_findings(observed: &Observed) -> (bool, bool, bool) {
    let content = observed.content;
    let bar_colours = title_bar_colours();
    let plain = |colour: [u8; 4]| bar_colours.contains(&colour);
    let drawn = |colour: [u8; 4]| !plain(colour) && colour != BACKGROUND_COLOUR;
    let layout = layout_for(WINDOW_WIDTH);
    let close = close_button_pixels(&layout, content);
    let (_, _, title_width, _) = layout.title_bounds();
    let title = band_pixels(content, content.x, title_width.cast_signed());
    let band = band_pixels(content, content.x, WINDOW_WIDTH);
    let capture = &observed.capture;
    (
        pixels_where(capture, &band, plain) > band.len() / 2,
        pixels_where(capture, &close, drawn) > 0,
        pixels_where(capture, &title, drawn) > 0,
    )
}

pub fn assert_without_title_bar(observed: &Observed, preference: DecorationPreference) {
    let bar_colours = title_bar_colours();
    let title_bar_pixels = pixels_where(
        &observed.capture,
        &whole_frame_pixels(&observed.capture),
        |colour| bar_colours.contains(&colour),
    );
    assert_eq!(
        (observed.frame, title_bar_pixels),
        (Some(expected_frame(observed.content, 0)), 0),
        "a window at {:?} in {preference:?} mode must have its frame equal to its content and no pixel of the surface/titlebar colour",
        observed.content
    );
}

pub fn resized_bar_findings(
    capture: &CapturedFrame,
    content: Rectangle,
    window_width: i32,
) -> (bool, bool) {
    let colours = title_bar_colours();
    let added = band_pixels(
        content,
        content.x + WINDOW_WIDTH,
        window_width - WINDOW_WIDTH,
    );
    let close = close_button_pixels(&layout_for(window_width), content);
    let drawn = |colour: [u8; 4]| !colours.contains(&colour) && colour != BACKGROUND_COLOUR;
    (
        pixels_where(capture, &added, |colour| colours.contains(&colour)) > 0,
        pixels_where(capture, &close, drawn) > 0,
    )
}

pub fn shown_title_bar(running: &RunningCompositor, title: &str) -> Option<(i32, bool)> {
    let content = content_geometry(running, title)?;
    let frame = frame_of(running, title)?;
    let capture = running.render_frame().ok()?;
    let colours = title_bar_colours();
    let painted = pixels_where(&capture, &whole_frame_pixels(&capture), |colour| {
        colours.contains(&colour)
    });
    let half_a_bar = (WINDOW_WIDTH * TITLE_BAR_HEIGHT / 2).unsigned_abs() as usize;
    Some((frame.height - content.height, painted > half_a_bar))
}
