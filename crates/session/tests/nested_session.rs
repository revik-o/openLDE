mod nested_desktop_support;
mod runtime_directory_support;
mod session_log_support;

use std::thread::sleep;
use std::time::{Duration, Instant};

use nested_desktop_support::{
    Desktop, WINDOW_HEIGHT, WINDOW_RGB, WINDOW_WIDTH, draw_frames_resizing_the_host_once, failed,
    open_desktop,
};
use openlde_compositor::{CapturedFrame, ToplevelSnapshot};
use openlde_end_to_end_testing::{EXIT_DEADLINE, NestedSessionError, OutputDescription};
use runtime_directory_support::temporary_runtime_directory;
use session_log_support::session_log_text;

const DRAW_TIMEOUT: Duration = Duration::from_secs(10);
const MATCHING_PERCENT: u64 = 90;
const MAXIMUM_BROKEN_PIPE_LINES: usize = 7;
const LOG_LEVELS: [&str; 5] = ["ERROR", "WARN", "INFO", "DEBUG", "TRACE"];
const BRIDGED_TARGET: &str = "wayland_backend";

fn matching_pixels(frame: &CapturedFrame) -> u64 {
    let [red, green, blue] = WINDOW_RGB;
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| frame.pixel_at(x, y) == Some([red, green, blue, 255]))
        .count()
        .try_into()
        .unwrap_or_default()
}

fn expected_pixels(desktop: &Desktop) -> Result<u64, String> {
    let host_window = desktop
        .host
        .toplevel_snapshots()
        .map_err(failed("the host must list its toplevels"))?
        .into_iter()
        .find(ToplevelSnapshot::is_mapped)
        .ok_or("the host must map the nested session window")?;
    let outputs = desktop
        .client
        .outputs()
        .map_err(failed("the nested session must list its outputs"))?;
    let (nested_width, nested_height) = outputs
        .first()
        .map(OutputDescription::logical_size)
        .ok_or("the nested session must advertise an output")?;
    let (host_width, host_height) = host_window.size();
    let horizontal = u64::from(WINDOW_WIDTH) * u64::try_from(host_width).unwrap_or_default()
        / u64::try_from(nested_width).unwrap_or(1).max(1);
    let vertical = u64::from(WINDOW_HEIGHT) * u64::try_from(host_height).unwrap_or_default()
        / u64::try_from(nested_height).unwrap_or(1).max(1);
    Ok(horizontal * vertical)
}

fn best_match_within(desktop: &mut Desktop, expected: u64, timeout: Duration) -> u64 {
    let deadline = Instant::now() + timeout;
    let mut best = 0;
    while Instant::now() < deadline && best * 100 < expected * MATCHING_PERCENT {
        desktop.window.request_frame_callback();
        let _ = desktop.client.dispatch_pending();
        best = desktop
            .host
            .render_frame()
            .map(|frame| matching_pixels(&frame))
            .unwrap_or_default()
            .max(best);
        sleep(Duration::from_millis(50));
    }
    best
}

fn standard_error_after_host_loss(mut desktop: Desktop) -> Result<String, String> {
    desktop.host.stop().map_err(failed("the host must stop"))?;
    desktop
        .session
        .wait_for_exit(EXIT_DEADLINE)
        .map_err(failed(
            "the nested session must exit when its host goes away",
        ))?;
    Ok(desktop.session.standard_error())
}

#[test]
fn test_window_colour_reaches_the_host_frame() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    let expected = expected_pixels(&desktop).expect("scale the window to the host");

    let matched = best_match_within(&mut desktop, expected, DRAW_TIMEOUT);

    assert!(
        matched * 100 >= expected * MATCHING_PERCENT && expected > 0,
        "the host frame must contain at least {MATCHING_PERCENT} percent of the {expected} \
         expected pixels of colour {WINDOW_RGB:?}, found {matched}"
    );
    desktop.host.stop().unwrap();
}

#[test]
fn nested_session_quits_cleanly_with_a_window_open() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    let started = Instant::now();

    let outcome = desktop.session.terminate().map(|status| status.code());

    assert!(
        matches!(outcome, Ok(Some(0))),
        "terminate must return exit code 0 with the window still open, got {outcome:?}"
    );
    assert!(
        started.elapsed() <= EXIT_DEADLINE,
        "terminate must finish within {EXIT_DEADLINE:?}, took {:?}",
        started.elapsed()
    );
    assert!(
        !desktop.socket_path.exists(),
        "the nested socket file {:?} must be gone after the session quit",
        desktop.socket_path
    );
    desktop.host.stop().unwrap();
}

#[test]
fn session_exits_when_the_host_goes_away() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    desktop.host.stop().unwrap();

    let outcome = desktop
        .session
        .wait_for_exit(EXIT_DEADLINE)
        .map(|status| status.code());

    assert!(
        matches!(outcome, Ok(Some(0 | 1))),
        "openlde --nested must exit with code 0 or 1 within {EXIT_DEADLINE:?} of its host going \
         away, got {outcome:?}"
    );
}

#[test]
fn host_loss_leaves_no_burst_of_broken_pipe_errors() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");

    let standard_error = standard_error_after_host_loss(desktop).expect("lose the host");

    assert!(
        !standard_error.is_empty(),
        "the harness must return what the nested session wrote to standard error, got nothing"
    );
    let broken_pipe_lines = standard_error
        .lines()
        .filter(|line| line.contains("Broken pipe"))
        .count();
    assert!(
        broken_pipe_lines <= MAXIMUM_BROKEN_PIPE_LINES,
        "losing the host must not leave a burst of errors on standard error, found \
         {broken_pipe_lines} lines with 'Broken pipe'"
    );
}

#[test]
fn host_loss_errors_all_come_through_the_log() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");

    let standard_error = standard_error_after_host_loss(desktop).expect("lose the host");

    let raw_lines: Vec<&str> = standard_error
        .lines()
        .filter(|line| line.contains("Broken pipe"))
        .filter(|line| !LOG_LEVELS.iter().any(|level| line.contains(level)))
        .collect();
    assert!(
        raw_lines.is_empty(),
        "every Broken pipe line must come through the log bridge with a level, found raw lines \
         {raw_lines:?}"
    );
}

#[test]
fn host_loss_reaches_the_session_log_through_the_bridge() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");

    let standard_error = standard_error_after_host_loss(desktop).expect("lose the host");
    let session_log = session_log_text(&runtime_directory.path().join("state"));

    assert!(
        standard_error.contains(BRIDGED_TARGET) || session_log.contains(BRIDGED_TARGET),
        "losing the host must leave at least one {BRIDGED_TARGET} record on standard error or in \
         the session log, got standard error {standard_error:?} and session log {session_log:?}"
    );
}

#[test]
fn terminating_the_nested_session_twice_is_safe() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    let first = desktop.session.terminate().map(|status| status.code());

    let second = desktop.session.terminate().map(|status| status.code());

    assert!(
        matches!(first, Ok(Some(0))),
        "the first terminate must return exit code 0, got {first:?}"
    );
    assert!(
        matches!(second, Ok(Some(0)) | Err(NestedSessionError::NotRunning)),
        "a second terminate must not signal the reaped process again, got {second:?}"
    );
    desktop.host.stop().unwrap();
}

#[test]
fn opening_a_window_logs_no_egl_error() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    draw_frames_resizing_the_host_once(&mut desktop).expect("draw frames with the window shown");
    desktop
        .session
        .terminate()
        .expect("quit the nested session");
    let session_log = session_log_text(&runtime_directory.path().join("state"));
    let standard_error = desktop.session.standard_error();

    let egl_errors: Vec<&str> = session_log
        .lines()
        .chain(standard_error.lines())
        .filter(|line| line.contains("[EGL]") && line.contains("ERROR"))
        .collect();

    assert!(
        egl_errors.is_empty(),
        "drawing a window must log no EGL error, found {} lines, the first {:?}",
        egl_errors.len(),
        egl_errors.first()
    );
    desktop.host.stop().unwrap();
}
