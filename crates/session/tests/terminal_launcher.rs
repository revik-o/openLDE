mod runtime_directory_support;

use std::ffi::{OsStr, OsString};
use std::fmt::Debug;
use std::fs::{Permissions, create_dir, read, set_permissions, write};
use std::io::Result as InputOutputResult;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{Compositor, CompositorError, RunningCompositor, ToplevelSnapshot};
use openlde_configuration::KeyboardLayout;
use openlde_end_to_end_testing::NestedSession;
use runtime_directory_support::temporary_runtime_directory;

const HOST_SOCKET: &str = "host";
const HOST_OPTIONS: &str = "altwin:swap_lalt_lwin";
const RETURN_KEY_CODE: u32 = 28;
const SUPER_KEY_CODE: u32 = 125;
const TERMINATION_SIGNAL_BIT: u64 = 1 << 14;
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(10);
const RETRY_INTERVAL: Duration = Duration::from_millis(250);
const MISSING_TERMINAL: &str = "no terminal program is installed";

static ONE_DESKTOP_AT_A_TIME: Mutex<()> = Mutex::new(());

#[derive(Builder)]
struct Launch {
    socket_name: String,
    report: Option<String>,
    log: String,
}

fn only_desktop() -> MutexGuard<'static, ()> {
    ONE_DESKTOP_AT_A_TIME
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

fn failed<Failure: Debug>(step: &'static str) -> impl FnOnce(Failure) -> String {
    move |failure| format!("{step}: {failure:?}")
}

fn quoted(value: &OsStr) -> Vec<u8> {
    [b"'", value.as_bytes(), b"'"].concat()
}

fn write_script(path: &Path, lines: &[Vec<u8>]) -> InputOutputResult<()> {
    let content = [b"#!/bin/bash".to_vec()]
        .iter()
        .chain(lines)
        .flat_map(|line| line.iter().copied().chain(*b"\n"))
        .collect::<Vec<u8>>();
    write(path, content)?;
    set_permissions(path, Permissions::from_mode(0o755))
}

fn write_terminal(terminal: &Path, report: &Path) -> InputOutputResult<()> {
    let partial = report.with_extension("partial");
    let partial = quoted(partial.as_os_str());
    write_script(
        terminal,
        &[
            b"PATH=/usr/bin:/bin".to_vec(),
            [&b"grep '^SigBlk' /proc/self/status > "[..], &partial].concat(),
            [&b"env >> "[..], &partial].concat(),
            [&b"mv "[..], &partial, b" ", &quoted(report.as_os_str())].concat(),
        ],
    )
}

fn write_session_wrapper(directory: &Path, terminal: &Path) -> InputOutputResult<PathBuf> {
    let tools = directory.join("tools");
    create_dir(&tools)?;
    symlink("/usr/bin/env", tools.join("env"))?;
    let wrapper = directory.join("openlde-with-terminal");
    let command = [
        &b"TERMINAL="[..],
        &quoted(terminal.as_os_str()),
        b" PATH=",
        &quoted(tools.as_os_str()),
        b" OPENLDE_LOG=info exec ",
        &quoted(OsStr::new(env!("CARGO_BIN_EXE_openlde"))),
        b" \"$@\" 2> ",
        &quoted(directory.join("session.log").as_os_str()),
    ]
    .concat();
    write_script(&wrapper, &[command])?;
    Ok(wrapper)
}

fn start_host(runtime_directory: &Path) -> Result<RunningCompositor, CompositorError> {
    let layout = KeyboardLayout::builder()
        .layout("us")
        .options(HOST_OPTIONS)
        .build();
    Compositor::builder()
        .runtime_directory(runtime_directory.to_path_buf())
        .socket_name(HOST_SOCKET)
        .keyboard_layout(layout)
        .build()
        .start_headless()
}

fn press_super_return(host: &RunningCompositor) -> Result<(), CompositorError> {
    host.press_key(SUPER_KEY_CODE)?;
    host.press_key(RETURN_KEY_CODE)?;
    host.release_key(RETURN_KEY_CODE)?;
    host.release_key(SUPER_KEY_CODE)
}

fn press_until_reported(host: &RunningCompositor, report: &Path) -> Result<(), CompositorError> {
    let deadline = Instant::now() + LAUNCH_TIMEOUT;
    while !report.exists() && Instant::now() < deadline {
        let window_shown = host
            .toplevel_snapshots()?
            .iter()
            .any(ToplevelSnapshot::is_mapped);
        if window_shown {
            press_super_return(host)?;
        }
        sleep(RETRY_INTERVAL);
    }
    Ok(())
}

fn text_of(path: &Path) -> Option<String> {
    read(path)
        .ok()
        .map(|content| String::from_utf8_lossy(&content).into_owned())
}

fn launch_terminal_named(name: OsString) -> Result<Launch, String> {
    let directory = temporary_runtime_directory().map_err(failed("temporary directory"))?;
    let terminal = directory.path().join(name);
    let report = directory.path().join("terminal.report");
    write_terminal(&terminal, &report).map_err(failed("write the terminal"))?;
    let wrapper = write_session_wrapper(directory.path(), &terminal)
        .map_err(failed("write the session wrapper"))?;
    let host = start_host(directory.path()).map_err(failed("start the host"))?;
    let mut session = NestedSession::builder()
        .binary(wrapper)
        .host_socket(directory.path().join(HOST_SOCKET))
        .runtime_directory(directory.path())
        .build()
        .start()
        .map_err(failed("start the nested session"))?;
    press_until_reported(&host, &report).map_err(failed("type Super+Return"))?;
    session.terminate().map_err(failed("end the session"))?;
    host.stop().map_err(failed("stop the host"))?;
    Ok(Launch::builder()
        .socket_name(session.socket_name().to_owned())
        .maybe_report(text_of(&report))
        .log(text_of(&directory.path().join("session.log")).unwrap_or_default())
        .build())
}

fn blocks_termination(report: &str) -> Option<bool> {
    report
        .lines()
        .find_map(|line| line.strip_prefix("SigBlk:"))
        .and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok())
        .map(|mask| mask & TERMINATION_SIGNAL_BIT != 0)
}

fn missing_variables<'name>(report: &str, expected: &'name [String]) -> Vec<&'name String> {
    expected
        .iter()
        .filter(|variable| !report.lines().any(|line| line == variable.as_str()))
        .collect()
}

#[test]
fn terminal_gets_the_session_environment_and_default_signals() {
    let _desktop = only_desktop();

    let launch = launch_terminal_named(OsString::from("terminal")).expect("launch the terminal");

    let report = launch.report.unwrap_or_default();
    let expected = [
        format!("WAYLAND_DISPLAY={}", launch.socket_name),
        "XDG_CURRENT_DESKTOP=openLDE".to_owned(),
        "XDG_SESSION_TYPE=wayland".to_owned(),
        "XDG_SESSION_DESKTOP=openlde".to_owned(),
    ];
    assert_eq!(
        (
            missing_variables(&report, &expected),
            blocks_termination(&report)
        ),
        (Vec::new(), Some(false)),
        "after Super+Return the terminal named by TERMINAL must see the session's variables and must not have SIGTERM blocked; session log:\n{}",
        launch.log
    );
}

#[test]
fn non_utf8_terminal_path_still_launches() {
    let _desktop = only_desktop();
    let name = OsString::from_vec(b"terminal-\xff".to_vec());

    let launch = launch_terminal_named(name).expect("run the session");

    assert_eq!(
        (
            launch.report.is_some(),
            launch.log.contains(MISSING_TERMINAL)
        ),
        (true, false),
        "a TERMINAL path that is not UTF-8 must be launched by Super+Return and never reported as missing; session log:\n{}",
        launch.log
    );
}
