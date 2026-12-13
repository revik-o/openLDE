use std::path::Path;

use openlde_compositor::{
    CapturedFrame, Compositor, CompositorError, HeadlessOutput, RunningCompositor,
};
use openlde_end_to_end_testing::{TestClient, TestClientError, process_runtime_directory};
use openlde_window_management::{Rectangle, automatic_scale};

mod buffer_support;
mod output_scale_support;
mod render_windows_support;

use output_scale_support::{TITLE, await_surface_state, map_window};
use render_windows_support::{WINDOW_HEIGHT, WINDOW_WIDTH, open_coloured_window};

const PIXEL_WIDTH: u32 = 2880;
const PIXEL_HEIGHT: u32 = 1620;
const SCALE: f64 = 1.5;
const WINDOW_COLOUR: [u8; 4] = [200, 40, 60, 255];
const BACKGROUND_COLOUR: [u8; 4] = [0, 0, 0, 255];

type PixelArea = (u32, u32, u32, u32);
type Advertised = ((i32, i32), i32);

fn start_scaled_compositor(scale: f64, name: &str) -> Result<RunningCompositor, CompositorError> {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"));
    Compositor::builder()
        .headless_output(
            HeadlessOutput::builder()
                .width(PIXEL_WIDTH)
                .height(PIXEL_HEIGHT)
                .scale(scale)
                .build(),
        )
        .runtime_directory(
            process_runtime_directory(directory, name).map_err(|_| CompositorError::Unavailable)?,
        )
        .socket_name("wl")
        .build()
        .start_headless()
}

fn to_pixels(logical: u32) -> u32 {
    (logical * 3).div_ceil(2)
}

fn expected_area(geometry: Rectangle) -> PixelArea {
    (
        to_pixels(geometry.x.unsigned_abs()),
        to_pixels(geometry.y.unsigned_abs()),
        to_pixels(WINDOW_WIDTH),
        to_pixels(WINDOW_HEIGHT),
    )
}

fn painted_area(frame: &CapturedFrame) -> Option<PixelArea> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| frame.pixel_at(x, y) != Some(BACKGROUND_COLOUR))
        .map(|(x, y)| (x, y, x, y))
        .reduce(|(left, top, right, bottom), (x, y, _, _)| {
            (left.min(x), top.min(y), right.max(x), bottom.max(y))
        })
        .map(|(left, top, right, bottom)| (left, top, right - left + 1, bottom - top + 1))
}

fn advertised_outputs(client: &TestClient) -> Result<Vec<Advertised>, TestClientError> {
    let outputs = client.outputs()?;
    Ok(outputs
        .iter()
        .map(|output| (output.logical_size(), output.scale()))
        .collect())
}

fn assert_window_drawn_scaled(frame: &CapturedFrame, geometry: Rectangle) {
    let area = expected_area(geometry);
    assert_eq!(
        painted_area(frame),
        Some(area),
        "the window at {geometry:?} must be drawn at 1.5 times its logical size"
    );
    let (left, top, width, height) = area;
    assert_eq!(
        frame.pixel_at(left + width / 2, top + height / 2),
        Some(WINDOW_COLOUR),
        "the painted area must show the window"
    );
}

#[test]
fn a_scaled_output_reports_its_logical_size() {
    let scale = automatic_scale(PIXEL_WIDTH, PIXEL_HEIGHT);
    assert_eq!(
        Some(scale),
        Some(SCALE),
        "a 2880 by 1620 output must get the automatic scale 1.5"
    );
    let running =
        start_scaled_compositor(scale, "scaled-output").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    assert_eq!(
        advertised_outputs(&client).expect("read outputs"),
        [((1920, 1080), 2)],
        "one output with its logical size and the whole scale above 1.5"
    );
    let _window = open_coloured_window(&mut client, WINDOW_COLOUR).expect("map a window");
    let geometry = running
        .window_frame("Rendered")
        .expect("read the window frame")
        .expect("the window has a position");

    let frame = running.render_frame().expect("render a frame");

    assert_eq!(
        (frame.width(), frame.height()),
        (PIXEL_WIDTH, PIXEL_HEIGHT),
        "the frame must have the pixel size of the output"
    );
    assert_window_drawn_scaled(&frame, geometry);
}

#[test]
fn a_surface_on_a_scaled_output_is_told_its_output_and_scale() {
    let running =
        start_scaled_compositor(SCALE, "scaled-surface").expect("start headless compositor");
    let mut surface = map_window(running.socket_path()).expect("map a window");
    assert!(
        running
            .window_frame(TITLE)
            .expect("read the window frame")
            .is_some(),
        "the window must be mapped on the output"
    );

    let told = await_surface_state(&mut surface).expect("read the surface events");

    assert_eq!(
        told,
        (6, true, Some(2)),
        "(wl_compositor version, wl_surface.enter for the output, preferred_buffer_scale)"
    );
}
