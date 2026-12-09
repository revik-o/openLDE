mod focus_support;

use std::env::{current_exe, var_os};
use std::io::Result as InputOutputResult;
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel as reply_channel;
use std::thread::spawn;
use std::time::Duration;

use bon::Builder;
use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_configuration::KeyboardLayout;
use openlde_end_to_end_testing::{TestClient, TestWindow, runtime_directory};
use smithay::reexports::calloop::channel::channel;
use tempfile::TempDir;
use tracing_subscriber::fmt;

use focus_support::{dispatch_while, geometry_of, open_coloured_window};

const ESCAPE_KEY_CODE: u32 = 1;
const Q_KEY_CODE: u32 = 16;
const RETURN_KEY_CODE: u32 = 28;
const MARKER_KEY_CODE: u32 = 30;
const SHIFT_KEY_CODE: u32 = 42;
const SUPER_KEY_CODE: u32 = 125;
const CAPS_LOCK_KEY_CODE: u32 = 58;
const LEFT_BUTTON: u32 = 0x110;
const INSET: i32 = 4;
const COLOUR: [u8; 3] = [60, 40, 120];
const QUIT_TIMEOUT: Duration = Duration::from_secs(1);
const LOGGING_CHILD: &str = "OPENLDE_SHORTCUT_LOGGING_CHILD";

type Launcher = Box<dyn Fn() + Send>;

#[derive(Builder)]
struct ShortcutDesktop {
    client: TestClient,
    running: RunningCompositor,
    _runtime_directory: TempDir,
}

fn start_desktop(launcher: Option<Launcher>) -> Option<ShortcutDesktop> {
    start_desktop_with(KeyboardLayout::default(), launcher)
}

fn start_desktop_with(
    layout: KeyboardLayout,
    launcher: Option<Launcher>,
) -> Option<ShortcutDesktop> {
    let directory = runtime_directory("openlde-shortcut-test-").ok()?;
    let running = Compositor::builder()
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wayland")
        .keyboard_layout(layout)
        .maybe_open_terminal(launcher)
        .build()
        .start_headless()
        .ok()?;
    let client = TestClient::connect(running.socket_path()).ok()?;
    Some(
        ShortcutDesktop::builder()
            .client(client)
            .running(running)
            .runtime_directory(directory)
            .build(),
    )
}

fn counting_launcher() -> (Arc<AtomicUsize>, Launcher) {
    let run_count = Arc::new(AtomicUsize::new(0));
    let counted = run_count.clone();
    let launcher = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    });
    (run_count, launcher)
}

fn press_in_order(running: &RunningCompositor, keys: &[u32]) -> Result<(), CompositorError> {
    keys.iter().try_for_each(|&key| running.press_key(key))
}

fn release_in_order(running: &RunningCompositor, keys: &[u32]) -> Result<(), CompositorError> {
    keys.iter().try_for_each(|&key| running.release_key(key))
}

fn press_return_chord(
    running: &RunningCompositor,
    released: [u32; 2],
) -> Result<(), CompositorError> {
    press_in_order(running, &[SUPER_KEY_CODE, RETURN_KEY_CODE])?;
    release_in_order(running, &released)
}

fn log_return_chord_to_standard_output() -> Option<()> {
    fmt().with_ansi(false).try_init().ok()?;
    let desktop = start_desktop(None)?;
    press_return_chord(&desktop.running, [RETURN_KEY_CODE, SUPER_KEY_CODE]).ok()?;
    desktop.running.stop().ok()
}

fn rerun_as_logging_child(test_name: &str) -> InputOutputResult<Output> {
    Command::new(current_exe()?)
        .args([test_name, "--exact", "--include-ignored", "--nocapture"])
        .env(LOGGING_CHILD, "1")
        .output()
}

impl ShortcutDesktop {
    fn type_marker(&mut self, receiver: &TestWindow) -> Result<(), CompositorError> {
        press_in_order(&self.running, &[MARKER_KEY_CODE])?;
        release_in_order(&self.running, &[MARKER_KEY_CODE])?;
        dispatch_while(&mut self.client, || {
            !receiver.received_keys().contains(&(MARKER_KEY_CODE, false))
        })
        .map_err(|_| CompositorError::Unavailable)
    }

    fn type_super_q_in_second_group(
        &mut self,
        receiver: &TestWindow,
    ) -> Result<(), CompositorError> {
        press_in_order(&self.running, &[CAPS_LOCK_KEY_CODE])?;
        release_in_order(&self.running, &[CAPS_LOCK_KEY_CODE])?;
        press_in_order(&self.running, &[SUPER_KEY_CODE, Q_KEY_CODE])?;
        release_in_order(&self.running, &[Q_KEY_CODE, SUPER_KEY_CODE])?;
        dispatch_while(&mut self.client, || !receiver.close_requested())
            .map_err(|_| CompositorError::Unavailable)?;
        self.type_marker(receiver)
    }

    fn click_window(&self, title: &str) -> Option<()> {
        let geometry = geometry_of(&self.running, title)?;
        let (x, y) = (geometry.x + INSET, geometry.y + INSET);
        self.running
            .move_pointer_to(f64::from(x), f64::from(y))
            .ok()?;
        self.running.press_pointer_button(LEFT_BUTTON).ok()?;
        self.running.release_pointer_button(LEFT_BUTTON).ok()
    }
}

fn events_of(window: &TestWindow, key: u32) -> Vec<(u32, bool)> {
    window
        .received_keys()
        .into_iter()
        .filter(|(received, _)| *received == key)
        .collect()
}

fn marker_arrived(window: &TestWindow) -> bool {
    !events_of(window, MARKER_KEY_CODE).is_empty()
}

#[test]
fn super_return_calls_the_terminal_launcher() {
    let (run_count, launcher) = counting_launcher();
    let mut desktop = start_desktop(Some(launcher)).expect("start the compositor and connect");
    let focused = open_coloured_window(&mut desktop.client, ("Focused", COLOUR)).expect("map");

    press_return_chord(&desktop.running, [RETURN_KEY_CODE, SUPER_KEY_CODE])
        .expect("type Super+Return");
    press_return_chord(&desktop.running, [SUPER_KEY_CODE, RETURN_KEY_CODE])
        .expect("type Super+Return, releasing Super first");
    desktop.type_marker(&focused).expect("type the marker key");

    assert_eq!(
        (
            marker_arrived(&focused),
            run_count.load(Ordering::SeqCst),
            events_of(&focused, RETURN_KEY_CODE),
        ),
        (true, 2, Vec::new()),
        "after two presses of Super+Return, the second with Super released first, the marker key must arrive, the launcher must have run once per press and the focused client must have received neither a press nor a release of Return"
    );
}

#[test]
fn super_return_without_a_launcher_is_still_swallowed() {
    let mut desktop = start_desktop(None).expect("start the compositor and connect");
    let focused = open_coloured_window(&mut desktop.client, ("Focused", COLOUR)).expect("map");

    press_return_chord(&desktop.running, [RETURN_KEY_CODE, SUPER_KEY_CODE])
        .expect("type Super+Return");
    desktop.type_marker(&focused).expect("type the marker key");

    assert_eq!(
        (
            marker_arrived(&focused),
            events_of(&focused, RETURN_KEY_CODE),
        ),
        (true, Vec::new()),
        "without a terminal launcher, Super+Return must still be kept from the focused client while the marker key arrives"
    );
}

#[test]
fn super_q_closes_the_focused_window() {
    let mut desktop = start_desktop(None).expect("start the compositor and connect");
    let focused = open_coloured_window(&mut desktop.client, ("Focused", COLOUR))
        .expect("map the lower window");
    let unfocused = open_coloured_window(&mut desktop.client, ("Unfocused", COLOUR))
        .expect("map the upper window");
    desktop
        .click_window("Focused")
        .expect("click the lower window to focus it");

    press_in_order(&desktop.running, &[SUPER_KEY_CODE, Q_KEY_CODE]).expect("press Super+Q");
    release_in_order(&desktop.running, &[Q_KEY_CODE, SUPER_KEY_CODE]).expect("release Super+Q");
    dispatch_while(&mut desktop.client, || !focused.close_requested())
        .expect("wait for the close request");
    desktop.type_marker(&focused).expect("type the marker key");

    assert_eq!(
        (
            marker_arrived(&focused),
            focused.close_requested(),
            unfocused.close_requested(),
            events_of(&focused, Q_KEY_CODE),
        ),
        (true, true, false, Vec::new()),
        "Super+Q must send xdg_toplevel.close to the focused window only, and the focused client must receive neither a press nor a release of Q"
    );
}

#[test]
fn quit_chord_ends_run_until() {
    let desktop = start_desktop(None).expect("start the compositor and connect");
    let running = desktop.running;
    press_in_order(&running, &[SUPER_KEY_CODE, SHIFT_KEY_CODE, ESCAPE_KEY_CODE])
        .expect("press Super+Shift+Escape");
    let (_never_shut_down, shutdown) = channel::<()>();
    let (outcome_sender, outcome) = reply_channel();

    spawn(move || outcome_sender.send(running.run_until(shutdown)));

    let ended = outcome.recv_timeout(QUIT_TIMEOUT);
    assert!(
        matches!(ended, Ok(Ok(()))),
        "run_until did not return Ok within one second of Super+Shift+Escape: {ended:?}"
    );
}

#[test]
fn super_q_closes_the_window_while_a_cyrillic_layout_is_active() {
    let layout = KeyboardLayout::builder()
        .layout("us,ru")
        .options("grp:caps_toggle")
        .build();
    let mut desktop = start_desktop_with(layout, None).expect("start the compositor and connect");
    let focused = open_coloured_window(&mut desktop.client, ("Focused", COLOUR)).expect("map");

    desktop
        .type_super_q_in_second_group(&focused)
        .expect("switch to the ru group, type Super+Q and the marker key");

    assert_eq!(
        (
            marker_arrived(&focused),
            focused.close_requested(),
            events_of(&focused, Q_KEY_CODE),
        ),
        (true, true, Vec::new()),
        "with the ru group active, Super+Q must send xdg_toplevel.close to the focused window, and the client must receive neither a press nor a release of the key"
    );
}

#[test]
fn super_return_without_a_launcher_logs_a_warning() {
    if var_os(LOGGING_CHILD).is_some() {
        log_return_chord_to_standard_output().expect("type Super+Return with logging");
        return;
    }

    let output = rerun_as_logging_child("super_return_without_a_launcher_logs_a_warning")
        .expect("run this test again in a process of its own");

    let logged = String::from_utf8_lossy(&output.stdout);
    let errors = String::from_utf8_lossy(&output.stderr);
    let warned = logged
        .lines()
        .any(|line| line.contains("WARN") && line.contains("terminal"));
    assert_eq!(
        (output.status.success(), warned, errors.contains("terminal")),
        (true, true, false),
        "Super+Return without a launcher must log a tracing event at level WARN that mentions the terminal and write nothing about it to standard error\nstandard output:\n{logged}\nstandard error:\n{errors}"
    );
}
