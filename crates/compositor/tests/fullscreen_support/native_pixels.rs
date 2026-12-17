use openlde_compositor::{CapturedFrame, HeadlessOutput};

use crate::fullscreen_support::await_seen;
use crate::fullscreen_support::fill::{BLACK, shown};
use crate::fullscreen_support::small_fullscreen::BACKGROUND;
use crate::fullscreen_support::two_outputs::{
    TwoOutputs, area_in, open_records_capturing, screen_records,
};

const OTHER_NAME: &str = "TEST-2";
const OTHER_PIXELS: (u32, u32) = (1280, 720);
const LEFT_PIXELS: (u32, u32) = (1920, 1080);
const FRACTIONAL: Screens = (2.25, (853, 480), (569, 320));
const QUARTER_STEP: Screens = (1.25, (1536, 864), (1024, 576));
const SAMPLED_ROWS: [u32; 3] = [0, 540, 1079];
const SAMPLED_COLUMNS: [u32; 3] = [0, 960, 1919];

type Placed = ((u32, u32), f64, (u32, u32));
type Screens = (f64, (u32, u32), (u32, u32));
type Sample = ((u32, u32), Option<[u8; 4]>);
type Uncovered = Vec<(f64, Vec<Sample>)>;

fn native_screens((scale, left, right): Screens) -> [Placed; 2] {
    [(LEFT_PIXELS, scale, left), (OTHER_PIXELS, scale, right)]
}

fn open_native_screens(screens: [Placed; 2]) -> Option<TwoOutputs> {
    let [((width, height), scale, _), _] = screens;
    let capture = HeadlessOutput::builder()
        .width(width)
        .height(height)
        .scale(scale)
        .build();
    let sizes = screens.map(|(_, _, logical)| logical);
    open_records_capturing(screen_records(screens), (Some(capture), sizes))
}

fn native_sample(capture: &CapturedFrame, (column, row): (u32, u32)) -> Sample {
    let (_, colour) = shown(capture, (column.cast_signed(), row.cast_signed()));
    ((column, row), colour)
}

fn edge_points(capture: &CapturedFrame) -> Vec<(u32, u32)> {
    let last_column = capture.width() - 1;
    let last_row = capture.height() - 1;
    SAMPLED_ROWS
        .into_iter()
        .map(|row| (last_column, row))
        .chain(SAMPLED_COLUMNS.into_iter().map(|column| (column, last_row)))
        .collect()
}

fn uncovered_edge(screens: Screens) -> Option<Vec<Sample>> {
    let mut desktop = open_native_screens(native_screens(screens))?;
    desktop.covering_after_asking_for(0)?;
    let capture = desktop.running.render_frame().ok()?;
    let uncovered = edge_points(&capture)
        .into_iter()
        .map(|point| native_sample(&capture, point))
        .filter(|&(_, colour)| colour == Some(BLACK) || colour == Some(BACKGROUND))
        .collect();
    Some(uncovered)
}

pub fn uncovered_at_fractional_scales() -> Option<Uncovered> {
    [FRACTIONAL, QUARTER_STEP]
        .into_iter()
        .map(|screens| Some((screens.0, uncovered_edge(screens)?)))
        .collect::<Option<Uncovered>>()
        .map(|scales| {
            scales
                .into_iter()
                .filter(|(_, samples)| !samples.is_empty())
                .collect()
        })
}

fn move_to_the_right(desktop: &mut TwoOutputs) -> Option<bool> {
    let left = area_in(desktop.sizes, 0)?;
    desktop.window.hold_configures();
    desktop
        .client
        .request_fullscreen_on(&desktop.window, OTHER_NAME)
        .ok()?;
    let moved = await_seen(
        || desktop.observe(),
        |seen| seen.1.1.is_some_and(|frame| frame.x >= left.width),
    );
    Some(moved.1.1.is_some_and(|frame| frame.x >= left.width))
}

pub fn drawn_on_the_neighbour_boundary() -> Option<(bool, Vec<Sample>)> {
    let mut desktop = open_native_screens(native_screens(FRACTIONAL))?;
    let (seen, wanted) = desktop.covering_after_asking_for(0)?;
    let moved = move_to_the_right(&mut desktop)?;
    let capture = desktop.running.render_frame().ok()?;
    let last_column = capture.width() - 1;
    let spilled = SAMPLED_ROWS
        .into_iter()
        .map(|row| native_sample(&capture, (last_column, row)))
        .filter(|&(_, colour)| colour != Some(BLACK))
        .collect();
    Some((moved && seen == wanted, spilled))
}
