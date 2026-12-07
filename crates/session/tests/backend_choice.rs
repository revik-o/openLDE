mod runtime_directory_support;

use std::io::{BufRead, BufReader, Error as IoError};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::channel;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use openlde_configuration::BackendChoice;
use openlde_end_to_end_testing::TestClient;
use openlde_session::{DisplayEnvironment, ResolvedBackend};
use runtime_directory_support::temporary_runtime_directory;
use rustix::process::{Pid, Signal, kill_process};

const HEADLESS_SOCKET: &str = "openlde-headless-test";
const ANNOUNCEMENT_PREFIX: &str = "WAYLAND_DISPLAY=";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);

fn environment(wayland: Option<&str>, x11: Option<&str>) -> DisplayEnvironment {
    DisplayEnvironment::builder()
        .wayland_display(wayland.map(str::to_owned))
        .x11_display(x11.map(str::to_owned))
        .build()
}

fn wait_for_exit(process: &mut Child) -> Option<ExitStatus> {
    let deadline = Instant::now() + SHUTDOWN_TIMEOUT;
    while Instant::now() < deadline {
        if let Ok(Some(status)) = process.try_wait() {
            return Some(status);
        }
        sleep(Duration::from_millis(10));
    }
    None
}

struct HeadlessProcess(Child);

fn start_headless(runtime_directory: &Path) -> Result<HeadlessProcess, IoError> {
    Command::new(env!("CARGO_BIN_EXE_openlde"))
        .args(["--headless", "--socket", HEADLESS_SOCKET])
        .env("XDG_RUNTIME_DIR", runtime_directory)
        .env("XDG_STATE_HOME", runtime_directory.join("state"))
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DISPLAY")
        .stdout(Stdio::piped())
        .spawn()
        .map(HeadlessProcess)
}

fn announced_socket(process: &mut HeadlessProcess) -> Option<String> {
    let output = process.0.stdout.take()?;
    let (sender, receiver) = channel();
    spawn(move || {
        let announced = BufReader::new(output)
            .lines()
            .map_while(Result::ok)
            .find_map(|line| line.strip_prefix(ANNOUNCEMENT_PREFIX).map(str::to_owned));
        let _ = sender.send(announced);
    });
    receiver.recv_timeout(STARTUP_TIMEOUT).ok().flatten()
}

impl Drop for HeadlessProcess {
    fn drop(&mut self) {
        self.0.kill().and_then(|()| self.0.wait()).ok();
    }
}

#[test]
fn nested_when_a_wayland_display_is_set() {
    let wayland = environment(Some("wayland-0"), None);
    let x11_only = environment(None, Some(":0"));
    let both = environment(Some("wayland-0"), Some(":0"));

    for (name, display) in [("wayland", wayland), ("x11", x11_only), ("both", both)] {
        assert_eq!(
            ResolvedBackend::choose(BackendChoice::Automatic, &display),
            ResolvedBackend::Nested,
            "Automatic with the {name} display set must resolve to Nested"
        );
    }
}

#[test]
fn drm_when_started_from_a_console() {
    let console = environment(None, None);
    let desktop = environment(Some("wayland-0"), Some(":0"));

    assert_eq!(
        ResolvedBackend::choose(BackendChoice::Automatic, &console),
        ResolvedBackend::Drm,
        "Automatic with neither display set must resolve to Drm"
    );
    assert_eq!(
        ResolvedBackend::choose(BackendChoice::Drm, &desktop),
        ResolvedBackend::Drm,
        "an explicit Drm choice must win over a running desktop"
    );
    assert_eq!(
        ResolvedBackend::choose(BackendChoice::Nested, &console),
        ResolvedBackend::Nested,
        "an explicit Nested choice must win over a console"
    );
}

#[test]
fn headless_when_requested() {
    let desktop = environment(Some("wayland-0"), Some(":0"));
    assert_eq!(
        ResolvedBackend::choose(BackendChoice::Headless, &desktop),
        ResolvedBackend::Headless,
        "a Headless choice must resolve to Headless"
    );

    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut process = start_headless(runtime_directory.path()).unwrap();
    assert_eq!(
        announced_socket(&mut process).as_deref(),
        Some(HEADLESS_SOCKET),
        "openlde --headless --socket must print WAYLAND_DISPLAY=<socket> on stdout"
    );

    let client = TestClient::connect(&runtime_directory.path().join(HEADLESS_SOCKET))
        .expect("a test client must connect to the headless socket");
    let interfaces = client.global_interfaces().unwrap();
    assert!(
        interfaces.iter().any(|name| name == "xdg_wm_base"),
        "the headless compositor must offer xdg_wm_base, got {interfaces:?}"
    );

    kill_process(Pid::from_child(&process.0), Signal::TERM).unwrap();
    let status = wait_for_exit(&mut process.0);
    assert_eq!(
        status.and_then(|status| status.code()),
        Some(0),
        "openlde --headless must exit with code 0 within 2 s of SIGTERM, got {status:?}"
    );
}
