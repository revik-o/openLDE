mod host_environment;
mod nested_resize_support;

use std::process::ExitCode;
use std::time::Duration;

use nested_resize_support::{
    HostedRun, Scenario, WINDOW_HEIGHT, WINDOW_WIDTH, observe, run_suite, serve_nested, wait_for,
    window_pixel_count, with_hosted,
};

const ANNOUNCES: &str = "resized_host_window_announces_the_new_mode";
const VISIBLE: &str = "window_stays_visible_after_the_host_window_shrinks";
const SCENARIOS: [Scenario; 2] = [
    (ANNOUNCES, resized_host_window_announces_the_new_mode),
    (VISIBLE, window_stays_visible_after_the_host_window_shrinks),
];
const ENLARGED: (i32, i32) = (900, 600);
const SHRUNK: (i32, i32) = (640, 420);
const HOST_CORNER_PIXELS: u64 = 8;
const WAIT: Duration = Duration::from_secs(20);
const SETTLE: Duration = Duration::from_secs(5);
fn resized_host_window_announces_the_new_mode() -> Result<(), String> {
    with_hosted(ANNOUNCES, |run| {
        run.wait_for_mode(None)?;
        let before = run.initial_buffer_size()?;
        run.resize_host_window(ENLARGED)?;
        let (width, height) = run.changed_buffer_size(before)?;
        run.wait_for_mode(Some((width, height))).map(drop)
    })
}

fn shown_window(run: &HostedRun, settle: Duration, hidden: u64) -> Result<(), String> {
    let area = u64::from(WINDOW_WIDTH) * u64::from(WINDOW_HEIGHT);
    let sample = || run.frame().map(|frame| window_pixel_count(&frame));
    let description = format!(
        "the {WINDOW_WIDTH}x{WINDOW_HEIGHT} window must be drawn unscaled and complete, at most {hidden} pixels hidden"
    );
    let complete = |pixels: &u64| (area - hidden..=area).contains(pixels);
    wait_for((&description, settle), sample, complete).map(drop)
}
fn window_stays_visible_after_the_host_window_shrinks() -> Result<(), String> {
    with_hosted(VISIBLE, |run| {
        run.wait_for_mode(None)?;
        shown_window(run, WAIT, 0)?;
        let before = run.initial_buffer_size()?;
        run.resize_host_window(SHRUNK)?;
        run.changed_buffer_size(before)?;
        shown_window(run, SETTLE, HOST_CORNER_PIXELS)
    })
}

fn hosted(scenario: &str) -> Result<(), String> {
    let with_window = scenario == VISIBLE;
    serve_nested(move |socket_path| observe(socket_path, with_window))
}

fn main() -> ExitCode {
    run_suite(include_str!("nested_resize.rs"), &SCENARIOS, hosted)
}
