use std::fs::create_dir_all;
use std::path::{Path, PathBuf};

use openlde_compositor::{
    CapturedFrame, Compositor, CompositorError, HeadlessOutput, RunningCompositor,
};
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

const OUTPUT_WIDTH: u32 = 640;
const OUTPUT_HEIGHT: u32 = 480;
const WINDOW_WIDTH: u32 = 200;
const WINDOW_HEIGHT: u32 = 100;
const BACKGROUND_COLOUR: [u8; 4] = [18, 22, 28, 255];
const LOWER_COLOUR: [u8; 4] = [200, 40, 60, 255];
const UPPER_COLOUR: [u8; 4] = [30, 180, 90, 255];
const MISMATCHED_OUTPUTS: [(u32, u32, f64); 3] = [
    (800, OUTPUT_HEIGHT, 1.0),
    (OUTPUT_WIDTH, 600, 1.0),
    (OUTPUT_WIDTH, OUTPUT_HEIGHT, 2.0),
];

type Layer = (Rectangle, [u8; 4]);
type WrongPixel = (u32, u32, Option<[u8; 4]>);
type CapturedWindow = (TestClient, TestWindow, Rectangle, CapturedFrame);

fn runtime_directory_for(name: &str) -> Result<PathBuf, CompositorError> {
    let runtime_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    create_dir_all(&runtime_directory).map_err(|_| CompositorError::Unavailable)?;
    Ok(runtime_directory)
}

fn advertised_output(width: u32, height: u32, scale: f64) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(0))
        .name("HEADLESS-1")
        .pixel_width(width)
        .pixel_height(height)
        .scale(scale)
        .build()
}

fn start_with_headless_output(
    name: &str,
    outputs: Option<Vec<OutputRecord>>,
) -> Result<RunningCompositor, CompositorError> {
    let headless_output = HeadlessOutput::builder()
        .width(OUTPUT_WIDTH)
        .height(OUTPUT_HEIGHT)
        .scale(1.0)
        .build();
    Compositor::builder()
        .maybe_outputs(outputs)
        .headless_output(headless_output)
        .background_colour(BACKGROUND_COLOUR)
        .runtime_directory(runtime_directory_for(name)?)
        .socket_name("wl")
        .build()
        .start_headless()
}

fn start_rendering_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let record = advertised_output(OUTPUT_WIDTH, OUTPUT_HEIGHT, 1.0);
    start_with_headless_output(name, Some(vec![record]))
}

fn open_coloured_window(
    client: &mut TestClient,
    [red, green, blue, _]: [u8; 4],
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title("Rendered")
        .application_identifier("org.openlde.Rendered")
        .width(WINDOW_WIDTH)
        .height(WINDOW_HEIGHT)
        .colour(Colour::opaque(red, green, blue))
        .build();
    client.open_window(&request)
}

fn top_window_geometry(running: &RunningCompositor) -> Result<Option<Rectangle>, CompositorError> {
    match running.window_list_snapshot()?.last() {
        Some(record) => running.window_geometry(record.identifier),
        None => Ok(None),
    }
}

fn capture_mapped_window(running: &RunningCompositor) -> Result<CapturedWindow, CompositorError> {
    let mut client =
        TestClient::connect(running.socket_path()).map_err(|_| CompositorError::Unavailable)?;
    let window = open_coloured_window(&mut client, LOWER_COLOUR)
        .map_err(|_| CompositorError::Unavailable)?;
    let geometry = top_window_geometry(running)?.ok_or(CompositorError::Unavailable)?;
    Ok((client, window, geometry, running.render_frame()?))
}

fn contains(area: Rectangle, x: u32, y: u32) -> bool {
    let horizontal = i64::from(x) - i64::from(area.x);
    let vertical = i64::from(y) - i64::from(area.y);
    (0..i64::from(area.width)).contains(&horizontal)
        && (0..i64::from(area.height)).contains(&vertical)
}

fn positions(width: u32, height: u32) -> impl Iterator<Item = (u32, u32)> {
    (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
}

fn output_positions() -> impl Iterator<Item = (u32, u32)> {
    positions(OUTPUT_WIDTH, OUTPUT_HEIGHT)
}

fn first_wrong_pixel(frame: &CapturedFrame, bottom_to_top: &[Layer]) -> Option<WrongPixel> {
    output_positions().find_map(|(x, y)| {
        let expected = bottom_to_top
            .iter()
            .rev()
            .find(|(area, _)| contains(*area, x, y))
            .map_or(BACKGROUND_COLOUR, |(_, colour)| *colour);
        let actual = frame.pixel_at(x, y);
        (actual != Some(expected)).then_some((x, y, actual))
    })
}

fn damage_covers(damage: &[Rectangle], area: Rectangle) -> bool {
    output_positions()
        .filter(|&(x, y)| contains(area, x, y))
        .all(|(x, y)| damage.iter().any(|region| contains(*region, x, y)))
}

#[test]
fn window_pixels_appear_at_its_position() {
    let running = start_rendering_compositor("draw-one").expect("start headless compositor");

    let (_client, _window, geometry, frame) =
        capture_mapped_window(&running).expect("map a window and render a frame");

    assert_eq!(
        first_wrong_pixel(&frame, &[(geometry, LOWER_COLOUR)]),
        None,
        "the window colour must fill exactly its geometry {geometry:?}, background elsewhere"
    );
}

#[test]
fn upper_window_covers_lower_window() {
    let running = start_rendering_compositor("draw-two").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let _lower_window = open_coloured_window(&mut client, LOWER_COLOUR).expect("map lower window");
    let lower = top_window_geometry(&running)
        .expect("read the lower geometry")
        .expect("the lower window has a position");
    let _upper_window = open_coloured_window(&mut client, UPPER_COLOUR).expect("map upper window");
    let upper = top_window_geometry(&running)
        .expect("read the upper geometry")
        .expect("the upper window has a position");
    assert!(
        upper != lower && contains(lower, upper.x.unsigned_abs(), upper.y.unsigned_abs()),
        "the windows must overlap partly: lower {lower:?}, upper {upper:?}"
    );

    let frame = running.render_frame().expect("render a frame");

    assert_eq!(
        first_wrong_pixel(&frame, &[(lower, LOWER_COLOUR), (upper, UPPER_COLOUR)]),
        None,
        "the upper window {upper:?} must cover the lower window {lower:?}"
    );
}

#[test]
fn unchanged_frame_reports_no_damage() {
    let running = start_rendering_compositor("damage").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect client");
    let _lower_window = open_coloured_window(&mut client, LOWER_COLOUR).expect("map a window");
    let lower = top_window_geometry(&running)
        .expect("read the window geometry")
        .expect("the mapped window has a position");

    let first = running.render_frame().expect("render the first frame");
    let unchanged = running.render_frame().expect("render an unchanged frame");
    let _upper_window = open_coloured_window(&mut client, UPPER_COLOUR).expect("map another");
    let upper = top_window_geometry(&running)
        .expect("read the new geometry")
        .expect("the new window has a position");
    let changed = running.render_frame().expect("render a changed frame");

    assert!(
        damage_covers(first.damage(), lower),
        "the first frame must report damage covering the window {lower:?}, got {:?}",
        first.damage()
    );
    assert_eq!(
        unchanged.damage(),
        &[],
        "a frame without changes must report no damage"
    );
    assert_eq!(
        first_wrong_pixel(&unchanged, &[(lower, LOWER_COLOUR)]),
        None,
        "a frame without changes must still show the window"
    );
    assert!(
        damage_covers(changed.damage(), upper),
        "a newly mapped window {upper:?} must be reported as damage, got {:?}",
        changed.damage()
    );
    assert_eq!(
        first_wrong_pixel(&changed, &[(lower, LOWER_COLOUR), (upper, UPPER_COLOUR)]),
        None,
        "the changed frame must show the newly mapped window {upper:?} above {lower:?}"
    );
}

#[test]
fn default_builder_captures_a_mapped_window() {
    let running = Compositor::builder()
        .runtime_directory(runtime_directory_for("default-builder").expect("create a directory"))
        .socket_name("wl")
        .build()
        .start_headless()
        .expect("start headless compositor");

    let (_client, _window, geometry, frame) =
        capture_mapped_window(&running).expect("map a window and render a frame");

    let shown_pixels = positions(frame.width(), frame.height())
        .filter(|&(x, y)| contains(geometry, x, y))
        .filter(|&(x, y)| frame.pixel_at(x, y) == Some(LOWER_COLOUR))
        .count();
    assert_eq!(
        shown_pixels,
        positions(WINDOW_WIDTH, WINDOW_HEIGHT).count(),
        "every pixel of the window at {geometry:?} must appear in the {} x {} frame",
        frame.width(),
        frame.height()
    );
}

#[test]
fn explicit_headless_output_captures_a_mapped_window() {
    let running = start_with_headless_output("explicit-headless", None)
        .expect("start headless compositor without outputs");

    let (_client, _window, geometry, frame) =
        capture_mapped_window(&running).expect("map a window and render a frame");

    assert_eq!(
        (frame.width(), frame.height()),
        (OUTPUT_WIDTH, OUTPUT_HEIGHT),
        "the frame must have the size of the headless output"
    );
    let window_pixels = output_positions()
        .filter(|&(x, y)| contains(geometry, x, y) && frame.pixel_at(x, y) == Some(LOWER_COLOUR))
        .count();
    assert_eq!(
        window_pixels,
        positions(WINDOW_WIDTH, WINDOW_HEIGHT).count(),
        "every pixel of the window at {geometry:?} must appear in the frame"
    );
}

#[test]
fn mismatched_advertised_output_is_rejected() {
    let running = start_with_headless_output("mismatch-connect", Some(Vec::new()))
        .expect("start headless compositor with no output connected");

    MISMATCHED_OUTPUTS
        .into_iter()
        .for_each(|(width, height, scale)| {
            let name = format!("mismatch-{width}-{height}-{scale}");
            let outputs = vec![advertised_output(width, height, scale)];

            let at_start = start_with_headless_output(&name, Some(outputs)).err();
            let connected = running.connect_output(advertised_output(width, height, scale));

            assert!(
                matches!(at_start, Some(CompositorError::Unavailable)),
                "starting with a {width} x {height} output at scale {scale} must fail, \
                 got {at_start:?}"
            );
            assert!(
                matches!(connected, Err(CompositorError::Unavailable)),
                "connecting a {width} x {height} output at scale {scale} must fail, \
                 got {connected:?}"
            );
        });

    let matching = running.connect_output(advertised_output(OUTPUT_WIDTH, OUTPUT_HEIGHT, 1.0));
    assert!(
        matching.is_ok(),
        "an output matching the headless output must still connect, got {matching:?}"
    );
}
