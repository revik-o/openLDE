mod host_environment;
mod nested_resize_support;

use std::env::{args, var};
use std::io::stdin;
use std::path::PathBuf;
use std::process::{ExitCode, exit};
use std::thread::spawn;
use std::time::Duration;

use nested_resize_support::{
    HOSTED_SCENARIO, HostedRun, WINDOW_HEIGHT, WINDOW_WIDTH, exit_after, observe, selected,
    wait_for, window_pixel_count, with_hosted,
};
use openlde_compositor::Compositor;
use smithay::reexports::calloop::channel::channel;

type Scenario = (&'static str, fn() -> Result<(), String>);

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
const HOSTED_TIMEOUT: Duration = Duration::from_secs(120);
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
    exit_after(HOSTED_TIMEOUT);
    let runtime_directory = var("XDG_RUNTIME_DIR").map_err(|error| format!("{error:?}"))?;
    let nested = Compositor::builder()
        .runtime_directory(PathBuf::from(runtime_directory))
        .socket_name("nested")
        .build()
        .start_nested()
        .map_err(|error| format!("{error:?}"))?;
    let socket_path = nested.socket_path().to_path_buf();
    let with_window = scenario == VISIBLE;
    spawn(move || {
        if let Err(message) = observe(&socket_path, with_window) {
            eprintln!("{message}");
            exit(1);
        }
    });
    let (sender, shutdown) = channel();
    spawn(move || {
        stdin().lines().for_each(|_| {});
        sender.send(()).ok();
    });
    nested
        .run_until(shutdown)
        .map_err(|error| format!("{error:?}"))
}

fn report((name, run): &Scenario) -> bool {
    let outcome = run();
    match &outcome {
        Ok(()) => println!("test {name} ... ok"),
        Err(message) => println!("test {name} ... FAILED\n{message}"),
    }
    outcome.is_err()
}

fn main() -> ExitCode {
    if let Ok(scenario) = var(HOSTED_SCENARIO) {
        return hosted(&scenario).map_or_else(
            |message| {
                eprintln!("{message}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
    }
    let arguments: Vec<String> = args().skip(1).collect();
    let names = SCENARIOS.map(|(name, _)| name);
    let chosen = selected(include_str!("nested_resize.rs"), &names, &arguments);
    let failures = SCENARIOS
        .iter()
        .filter(|(name, _)| chosen.contains(name))
        .filter(|scenario| report(scenario))
        .count();
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
