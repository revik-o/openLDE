mod registry_support;
mod toplevel_support;
mod window_open_support;

use std::env::var_os;
use std::error::Error;
use std::fmt::{Debug, Write as FormatWrite};
use std::io::Result as InputOutputResult;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::TestBinaryRun;
use openlde_window_management::Rectangle;
use tracing::field::{Field, Visit};
use tracing::subscriber::set_global_default;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::{Layer, Registry};

use window_open_support::{
    OUTPUT_HEIGHT, OUTPUT_WIDTH, PendingWindow, WINDOW_COLOUR, WINDOW_HEIGHT, WINDOW_WIDTH,
    latest_window_geometry, matching_pixels, start_headless_desktop,
};

const FIRST_APPLICATION: &str = "org.openlde.WindowOpenClock";
const SECOND_APPLICATION: &str = "org.openlde.WindowOpenNotes";
const PRE_COMMIT_DELAY: Duration = Duration::from_millis(100);
const FIRST_STAGE_DELAY: Duration = Duration::from_millis(60);
const SECOND_WINDOW_DELAY: Duration = Duration::from_millis(25);
const FIRST_MINIMUM_MILLISECONDS: f64 = 55.0;
const SECOND_MINIMUM_MILLISECONDS: f64 = 20.0;
const ROUNDING_TOLERANCE_MILLISECONDS: f64 = 5.0;
const LOGGING_CHILD: &str = "OPENLDE_WINDOW_OPEN_LOGGING_CHILD";

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type SharedLines = Arc<Mutex<Vec<String>>>;
type FirstWindowOutcome = (Vec<String>, f64, PendingWindow);

#[derive(Default)]
struct RecordedFields(String);

impl Visit for RecordedFields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let _ = write!(self.0, "{}={value:?} ", field.name());
    }
}

struct CaptureInformation(SharedLines);

impl<SubscriberType: Subscriber> Layer<SubscriberType> for CaptureInformation {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, SubscriberType>) {
        if *event.metadata().level() == Level::INFO {
            let mut recorded = RecordedFields::default();
            event.record(&mut recorded);
            if let Ok(mut lines) = self.0.lock() {
                lines.push(recorded.0);
            }
        }
    }
}

#[derive(Builder)]
struct WindowOpenMeasurement {
    first_before_render: Vec<String>,
    first_lines: Vec<String>,
    second_lines: Vec<String>,
    first_upper_milliseconds: f64,
    second_upper_milliseconds: f64,
}

fn lines_for(captured: &SharedLines, application_identifier: &str) -> Vec<String> {
    captured
        .lock()
        .map(|lines| {
            lines
                .iter()
                .filter(|line| line.contains(application_identifier))
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

fn elapsed_milliseconds(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

fn has_millisecond_in_range(line: Option<&String>, (minimum, maximum): (f64, f64)) -> bool {
    let Some(text) = line else {
        return false;
    };
    text.split(|character: char| !character.is_ascii_digit() && character != '.')
        .map(|token| token.trim_end_matches('.'))
        .filter(|token| token.starts_with(|character: char| character.is_ascii_digit()))
        .filter_map(|token| token.parse::<f64>().ok())
        .any(|value| (minimum..=maximum).contains(&value))
}

fn run_isolated_log_test(test_name: &str) -> InputOutputResult<(bool, String, String)> {
    let output = TestBinaryRun::builder()
        .test_name(test_name)
        .marker_variable(LOGGING_CHILD)
        .include_ignored(true)
        .build()
        .run()?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    Ok((output.status.success(), stdout, stderr))
}

fn measure_window_open_logs() -> ClientResult<WindowOpenMeasurement> {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let subscriber = Registry::default().with(CaptureInformation(Arc::clone(&captured)));
    set_global_default(subscriber)?;
    let (running, _directory) = start_headless_desktop()?;
    running
        .render_frame()
        .map_err(|error| format!("{error:?}"))?;
    let (first_before_render, first_elapsed, _first) = open_first_window(&running, &captured)?;
    let (second_elapsed, _second) = open_second_window(&running)?;
    running.stop().map_err(|error| format!("{error:?}"))?;
    Ok(WindowOpenMeasurement::builder()
        .first_before_render(first_before_render)
        .first_lines(lines_for(&captured, FIRST_APPLICATION))
        .second_lines(lines_for(&captured, SECOND_APPLICATION))
        .first_upper_milliseconds(first_elapsed + ROUNDING_TOLERANCE_MILLISECONDS)
        .second_upper_milliseconds(second_elapsed + ROUNDING_TOLERANCE_MILLISECONDS)
        .build())
}

fn open_first_window(
    running: &RunningCompositor,
    captured: &SharedLines,
) -> ClientResult<FirstWindowOutcome> {
    let mut window = PendingWindow::create(running.socket_path(), FIRST_APPLICATION)?;
    window.roundtrip()?;
    sleep(PRE_COMMIT_DELAY);
    let started = Instant::now();
    let serial = window.commit_initial()?.ok_or("no initial configure")?;
    sleep(FIRST_STAGE_DELAY);
    window.commit_first_buffer(serial, WINDOW_COLOUR)?;
    let before_render = lines_for(captured, FIRST_APPLICATION);
    running
        .render_frame()
        .map_err(|error| format!("{error:?}"))?;
    let elapsed = elapsed_milliseconds(started);
    running
        .render_frame()
        .map_err(|error| format!("{error:?}"))?;
    Ok((before_render, elapsed, window))
}

fn open_second_window(running: &RunningCompositor) -> ClientResult<(f64, PendingWindow)> {
    let mut window = PendingWindow::create(running.socket_path(), SECOND_APPLICATION)?;
    let started = Instant::now();
    let serial = window.commit_initial()?.ok_or("no initial configure")?;
    sleep(SECOND_WINDOW_DELAY);
    window.commit_first_buffer(serial, WINDOW_COLOUR)?;
    running
        .render_frame()
        .map_err(|error| format!("{error:?}"))?;
    Ok((elapsed_milliseconds(started), window))
}

fn output_area() -> Rectangle {
    Rectangle::builder()
        .x(0)
        .y(0)
        .width(OUTPUT_WIDTH.cast_signed())
        .height(OUTPUT_HEIGHT.cast_signed())
        .build()
}

fn window_log_summary(measurement: &WindowOpenMeasurement) -> (bool, usize, bool, usize, bool) {
    let first_bounds = (
        FIRST_MINIMUM_MILLISECONDS,
        measurement.first_upper_milliseconds,
    );
    let second_bounds = (
        SECOND_MINIMUM_MILLISECONDS,
        measurement.second_upper_milliseconds,
    );
    (
        measurement.first_before_render.is_empty(),
        measurement.first_lines.len(),
        has_millisecond_in_range(measurement.first_lines.first(), first_bounds),
        measurement.second_lines.len(),
        has_millisecond_in_range(measurement.second_lines.first(), second_bounds),
    )
}

#[test]
fn initial_configure_arrives_in_the_same_roundtrip() {
    let (running, _directory) = start_headless_desktop().expect("start headless compositor");
    let mut window =
        PendingWindow::create(running.socket_path(), FIRST_APPLICATION).expect("create toplevel");
    assert_eq!(
        window.configure_count(),
        0,
        "no configure may arrive before the first commit"
    );

    let serial = window
        .commit_initial()
        .expect("commit the empty surface and run one wl_display.sync roundtrip");

    assert!(
        serial.is_some() && window.configure_count() == 1,
        "the initial configure must arrive in the same wl_display.sync roundtrip, got serial={serial:?}, count={}",
        window.configure_count()
    );
    running.stop().expect("stop compositor");
}

#[test]
fn first_buffer_is_drawn_in_the_next_frame() {
    let (running, _directory) = start_headless_desktop().expect("start headless compositor");
    let mut window =
        PendingWindow::create(running.socket_path(), FIRST_APPLICATION).expect("create toplevel");
    let serial = window
        .commit_initial()
        .expect("commit the empty surface")
        .expect("receive the initial configure");
    let before = running
        .render_frame()
        .expect("render a frame before the first buffer");

    window
        .commit_first_buffer(serial, WINDOW_COLOUR)
        .expect("ack configure and commit the first buffer");
    let next_frame = running
        .render_frame()
        .expect("render the next frame after the first buffer");
    let geometry = latest_window_geometry(&running).expect("read placed window geometry");
    let expected_pixels = usize::try_from(WINDOW_WIDTH * WINDOW_HEIGHT).expect("pixel count");

    assert_eq!(
        (
            matching_pixels(&before, output_area(), WINDOW_COLOUR),
            matching_pixels(&next_frame, geometry, WINDOW_COLOUR),
        ),
        (0, expected_pixels),
        "before the first buffer no window pixels may appear, and the very next rendered frame must draw all {expected_pixels} pixels of the window at {geometry:?}"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn open_time_is_logged_with_the_application_id() {
    if var_os(LOGGING_CHILD).is_none() {
        let (succeeded, stdout, stderr) =
            run_isolated_log_test("open_time_is_logged_with_the_application_id")
                .expect("run the logging assertion in a child process");
        assert!(
            succeeded && stdout.contains("test result: ok. 1 passed;"),
            "the isolated window-open log test must pass:\nstdout:\n{stdout}\nstderr:\n{stderr}"
        );
        return;
    }

    let measurement = measure_window_open_logs().expect("open two windows with INFO logging");
    assert_eq!(
        window_log_summary(&measurement),
        (true, 1, true, 1, true),
        "each new window must emit one INFO log line after its first presented frame with its application identifier and milliseconds from first commit to first presented frame; first before render={:?}, first lines={:?} (expected in [{FIRST_MINIMUM_MILLISECONDS}, {:.1}]), second lines={:?} (expected in [{SECOND_MINIMUM_MILLISECONDS}, {:.1}])",
        measurement.first_before_render,
        measurement.first_lines,
        measurement.first_upper_milliseconds,
        measurement.second_lines,
        measurement.second_upper_milliseconds
    );
}
