use std::env::{current_exe, var};
use std::error::Error;
use std::fs::{Permissions, read_dir, read_to_string, set_permissions, write};
use std::io::{
    Error as InputOutputError, ErrorKind, Result as InputOutputResult, Write, stderr, stdout,
};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread::{Builder as ThreadBuilder, park, sleep};
use std::time::{Duration, Instant};

use openlde_end_to_end_testing::{
    NestedSession, NestedSessionError, OPEN_WINDOW_DEADLINE, runtime_directory, wait_for_exit,
};
use rustix::process::{Pid, Signal, kill_process};

const ROLE_VARIABLE: &str = "OPENLDE_TEST_DIAGNOSIS_ROLE";
const DRIVER_ROLE: &str = "driver";
const HELPER_ROLE: &str = "helper";
const THREAD_ANNOUNCEMENT: &str = "thread=";
const MASK_ANNOUNCEMENT: &str = "mask=";
const WAIT_RETURNED: &str = "the-wait-has-returned";
const THREADS_TEST: &str =
    "a_process_that_ignores_sigterm_is_reported_with_its_threads_states_and_wait_channels";
const ORDER_TEST: &str = "the_report_is_printed_before_the_process_is_killed";
const PARKED_THREAD: &str = "stuck-parker";
const SLEEPING_THREAD: &str = "stuck-sleeper";
const HELPER_LIFETIME: Duration = Duration::from_secs(60);
const SHORT_DEADLINE: Duration = Duration::from_millis(100);
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const SESSION_SCRIPT_NAME: &str = "stuck-session";
const SESSION_SCRIPT: &str = "#!/bin/sh
trap '' TERM
mkfifo \"$0.pipe\"
echo WAYLAND_DISPLAY=stuck
read line <> \"$0.pipe\"
";

fn run_this_test_binary(test_name: &str, role: &str) -> InputOutputResult<Command> {
    let mut command = Command::new("env");
    command
        .args(["--block-signal=USR1", "--ignore-signal=TERM"])
        .arg(current_exe()?)
        .args([test_name, "--exact", "--include-ignored", "--nocapture"])
        .env(ROLE_VARIABLE, role);
    Ok(command)
}

fn run_driver(test_name: &str) -> InputOutputResult<Output> {
    run_this_test_binary(test_name, DRIVER_ROLE)?.output()
}

fn run_stuck_helper() -> InputOutputResult<()> {
    ThreadBuilder::new()
        .name(PARKED_THREAD.to_owned())
        .spawn(|| {
            loop {
                park();
            }
        })?;
    ThreadBuilder::new()
        .name(SLEEPING_THREAD.to_owned())
        .spawn(|| sleep(HELPER_LIFETIME))?;
    sleep(HELPER_LIFETIME);
    Ok(())
}

fn status_field(status: &str, label: &str) -> String {
    status
        .lines()
        .find_map(|line| line.strip_prefix(label)?.strip_prefix(':'))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn read_thread(task: &Path) -> InputOutputResult<[String; 3]> {
    let name = read_to_string(task.join("comm"))?.trim().to_owned();
    let state = status_field(&read_to_string(task.join("status"))?, "State");
    let wait_channel = read_to_string(task.join("wchan"))?;
    Ok([name, state, wait_channel])
}

fn read_threads(process: u32) -> InputOutputResult<Vec<[String; 3]>> {
    read_dir(format!("/proc/{process}/task"))?
        .map(|entry| read_thread(&entry?.path()))
        .collect()
}

fn is_settled(threads: &[[String; 3]]) -> bool {
    [PARKED_THREAD, SLEEPING_THREAD]
        .iter()
        .all(|expected| threads.iter().any(|[name, _, _]| name == expected))
        && threads.iter().all(|[_, state, _]| state.starts_with('S'))
}

fn await_stuck_threads(process: u32) -> InputOutputResult<()> {
    let end = Instant::now() + OPEN_WINDOW_DEADLINE;
    while !is_settled(&read_threads(process)?) {
        if Instant::now() > end {
            return Err(InputOutputError::new(
                ErrorKind::TimedOut,
                "the helper never started its two sleeping threads",
            ));
        }
        sleep(POLL_INTERVAL);
    }
    Ok(())
}

fn announce_process(process: u32) -> InputOutputResult<()> {
    read_threads(process)?
        .iter()
        .try_for_each(|thread| writeln!(stdout(), "{THREAD_ANNOUNCEMENT}{}", thread.join("\t")))?;
    let status = read_to_string(format!("/proc/{process}/status"))?;
    ["SigPnd", "ShdPnd", "SigBlk"].iter().try_for_each(|label| {
        let mask = status_field(&status, label);
        writeln!(stdout(), "{MASK_ANNOUNCEMENT}{label}\t{mask}")
    })
}

fn observe_stuck_helper(helper: &mut Child) -> InputOutputResult<()> {
    let process = helper.id();
    await_stuck_threads(process)?;
    kill_process(Pid::from_child(helper), Signal::TERM)?;
    kill_process(Pid::from_child(helper), Signal::USR1)?;
    announce_process(process)?;
    if wait_for_exit(helper, SHORT_DEADLINE)?.is_some() {
        return Err(InputOutputError::other("the helper must not exit"));
    }
    writeln!(stderr(), "{WAIT_RETURNED}")
}

fn wait_for_stuck_helper() -> InputOutputResult<()> {
    let mut helper = run_this_test_binary(THREADS_TEST, HELPER_ROLE)?
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let observed = observe_stuck_helper(&mut helper);
    helper.kill()?;
    helper.wait()?;
    observed
}

fn terminate_stuck_session() -> Result<(), Box<dyn Error>> {
    let directory = runtime_directory("t1117-")?;
    let binary = directory.path().join(SESSION_SCRIPT_NAME);
    write(&binary, SESSION_SCRIPT)?;
    set_permissions(&binary, Permissions::from_mode(0o755))?;
    let mut session = NestedSession::builder()
        .binary(binary)
        .host_socket(directory.path().join("host"))
        .runtime_directory(directory.path())
        .build()
        .start()
        .map_err(|error| format!("the stuck session must start: {error:?}"))?;
    let outcome = session.terminate();
    if !matches!(outcome, Err(NestedSessionError::TimedOut)) {
        return Err(format!("the stuck session must time out, got {outcome:?}").into());
    }
    writeln!(stderr(), "{WAIT_RETURNED}")?;
    drop(session);
    Ok(())
}

fn announced<'output>(output: &'output str, announcement: &str) -> Vec<Vec<&'output str>> {
    output
        .lines()
        .filter_map(|line| line.split_once(announcement))
        .map(|(_, fields)| fields.split('\t').collect())
        .collect()
}

fn has_line_with(report: &str, fields: &[&str]) -> bool {
    report
        .lines()
        .any(|line| fields.iter().all(|field| line.contains(field)))
}

#[test]
fn a_process_that_ignores_sigterm_is_reported_with_its_threads_states_and_wait_channels() {
    match var(ROLE_VARIABLE).as_deref() {
        Ok(HELPER_ROLE) => return run_stuck_helper().unwrap(),
        Ok(DRIVER_ROLE) => return wait_for_stuck_helper().unwrap(),
        _ => {}
    }

    let output = run_driver(THREADS_TEST).unwrap();

    let standard_output = String::from_utf8_lossy(&output.stdout);
    let standard_error = String::from_utf8_lossy(&output.stderr);
    let report = standard_error.split_once(WAIT_RETURNED);
    assert!(
        output.status.success() && report.is_some(),
        "the driver must wait for the helper until the deadline, got {standard_error:?}"
    );
    let report = report.unwrap().0;
    let threads = announced(&standard_output, THREAD_ANNOUNCEMENT);
    let masks = announced(&standard_output, MASK_ANNOUNCEMENT);
    assert!(
        masks.contains(&vec!["ShdPnd", "0000000000000200"]),
        "the helper must hold a blocked SIGUSR1 pending, got {masks:?}"
    );
    for thread in &threads {
        assert!(
            has_line_with(report, thread),
            "the report must have a line with the name, state and wait channel {thread:?}, got {report:?}"
        );
    }
    for mask in &masks {
        assert!(
            has_line_with(report, mask),
            "the report must have a line with the signal mask {mask:?}, got {report:?}"
        );
    }
}

#[test]
fn the_report_is_printed_before_the_process_is_killed() {
    if var(ROLE_VARIABLE).as_deref() == Ok(DRIVER_ROLE) {
        return terminate_stuck_session().unwrap();
    }

    let output = run_driver(ORDER_TEST).unwrap();

    let standard_error = String::from_utf8_lossy(&output.stderr);
    let report = standard_error.split_once(WAIT_RETURNED);
    assert!(
        output.status.success() && report.is_some(),
        "the driver must see the stuck session time out, got {standard_error:?}"
    );
    let report = report.unwrap().0;
    assert!(
        has_line_with(report, &[SESSION_SCRIPT_NAME, "S (sleeping)"]),
        "the report of the still living process must be printed before terminate returns, and so before the drop kills it, got {report:?}"
    );
}
