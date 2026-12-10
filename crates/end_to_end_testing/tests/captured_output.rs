mod spawn_statements;
mod test_sources;

use std::env::{current_exe, var_os};
use std::fs::{read_link, read_to_string};
use std::io::Result as InputOutputResult;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::str::FromStr;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_end_to_end_testing::{
    CapturedProcess, EXIT_DEADLINE, NestedSession, NestedSessionError, runtime_directory,
    wait_for_exit,
};
use rustix::process::{Pid, Signal, kill_process};
use spawn_statements::spawns_without_standard_error;
use tempfile::TempDir;
use test_sources::{files_of_every_tests_directory, rust_files_under};

const DRIVER_VARIABLE: &str = "OPENLDE_TEST_CAPTURE_DRIVER";
const TAIL_TEST: &str = "the_captured_stderr_is_printed_when_the_test_fails";
const SILENT_SESSION_TEST: &str = "a_session_that_never_announces_leaves_its_reason_in_the_failure";
const DELIBERATE_FAILURE: &str = "the-driver-fails-on-purpose";
const TEN_MEBIBYTES_TO_STANDARD_ERROR: &str = "exec head -c 10485760 /dev/zero >&2";
const BEYOND_THE_TAIL: &str = "line-from-more-than-64-kibibytes-back";
const WITHIN_THE_TAIL: &str = "line-from-60-kibibytes-back";
const LAST_LINE: &str = "line-written-just-before-the-exit";
const LONG_COMPLAINT: &str = r#"
printf '%s\n' "$0" >&2
head -c 102400 /dev/zero | tr '\0' x >&2
printf '\n%s\n' "$1" >&2
head -c 61440 /dev/zero | tr '\0' x >&2
printf '\n%s\n' "$2" >&2
"#;
const WRITE_EXECUTABLE: &str = r#"printf '%s' "$1" > "$0" && chmod 700 "$0""#;
const SESSION_THAT_NAMES_ITS_STANDARD_ERROR: &str = r#"#!/bin/sh
trap 'exit 0' TERM
echo "WAYLAND_DISPLAY=$(readlink /proc/$$/fd/2)"
while :; do sleep 0.05; done
"#;
const REASON_FOR_SILENCE: &str = "the-session-says-why-it-cannot-start";
const SESSION_THAT_NEVER_ANNOUNCES: &str = "#!/bin/sh
echo the-session-says-why-it-cannot-start >&2
exit 1
";
const STARTS_OPENLDE: [&str; 2] = ["CARGO_BIN_EXE_openlde", "LIBGL_ALWAYS_SOFTWARE"];
const STARTS_OUTSIDE_THE_HELPER: [&str; 2] = [".spawn()", ".status()"];
const GRANDCHILD_TEST: &str = "a_grandchild_holding_standard_error_does_not_delay_the_test";
const LEAVE_A_GRANDCHILD: &str = r#"sleep 30 >/dev/null & echo "grandchild=$!" >&2"#;
const DROP_BOUND: Duration = Duration::from_secs(1);

fn run_failing_driver(test_name: &str) -> InputOutputResult<(bool, String)> {
    let output = Command::new(current_exe()?)
        .args([test_name, "--exact", "--include-ignored"])
        .env(DRIVER_VARIABLE, "1")
        .output()?;
    let printed = [&output.stdout, &output.stderr]
        .map(|stream| String::from_utf8_lossy(stream))
        .concat();
    Ok((!output.status.success(), printed))
}

fn stand_in_session(directory: &TempDir, script: &str) -> InputOutputResult<NestedSession> {
    let binary = directory.path().join("stand-in-session");
    let written = Command::new("sh")
        .args(["-c", WRITE_EXECUTABLE])
        .arg(&binary)
        .arg(script)
        .stderr(Stdio::null())
        .status()?;
    assert!(written.success(), "the stand-in session must be written");
    Ok(NestedSession::builder()
        .binary(binary)
        .host_socket(directory.path().join("host"))
        .runtime_directory(directory.path())
        .build())
}

fn start_stand_in(directory: &TempDir, script: &str) -> Result<NestedSession, NestedSessionError> {
    stand_in_session(directory, script)?.start()
}

fn starts_openlde_outside_the_helper(file: &Path) -> InputOutputResult<bool> {
    let source = read_to_string(file)?;
    Ok(STARTS_OPENLDE.iter().any(|mark| source.contains(mark))
        && STARTS_OUTSIDE_THE_HELPER
            .iter()
            .any(|call| source.contains(call)))
}

fn complain_at_length() -> InputOutputResult<(CapturedProcess, Option<ExitStatus>)> {
    let mut process = CapturedProcess::start(Command::new("sh").args([
        "-c",
        LONG_COMPLAINT,
        BEYOND_THE_TAIL,
        WITHIN_THE_TAIL,
        LAST_LINE,
    ]))?;
    let status = wait_for_exit(process.child(), EXIT_DEADLINE)?;
    Ok((process, status))
}

fn drop_after_leaving_a_grandchild() -> InputOutputResult<()> {
    let mut process = CapturedProcess::start(Command::new("sh").args(["-c", LEAVE_A_GRANDCHILD]))?;
    let status = wait_for_exit(process.child(), EXIT_DEADLINE)?;
    println!("process={}", process.child().id());
    println!("code={:?}", status.and_then(|status| status.code()));
    let dropping = Instant::now();
    drop(process);
    println!("drop-milliseconds={}", dropping.elapsed().as_millis());
    Ok(())
}

fn number_after<Number: FromStr>(printed: &str, label: &str) -> Option<Number> {
    let (_, rest) = printed.split_once(label)?;
    rest.split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

fn runs(process_identifier: i32) -> bool {
    read_to_string(format!("/proc/{process_identifier}/stat"))
        .is_ok_and(|stat| !stat.contains(") Z "))
}

fn still_runs_after(process_identifier: i32, bound: Duration) -> bool {
    let end = Instant::now() + bound;
    while runs(process_identifier) && Instant::now() < end {
        sleep(Duration::from_millis(10));
    }
    runs(process_identifier)
}

#[test]
fn a_child_blocked_on_a_full_stderr_pipe_never_happens_because_the_pipe_is_drained() {
    let mut process =
        CapturedProcess::start(Command::new("sh").args(["-c", TEN_MEBIBYTES_TO_STANDARD_ERROR]))
            .unwrap();

    let status = wait_for_exit(process.child(), EXIT_DEADLINE).unwrap();

    assert_eq!(
        status.and_then(|status| status.code()),
        Some(0),
        "a child that writes 10 MiB to standard error must exit with code 0 within \
         {EXIT_DEADLINE:?}, so its standard error must be drained, got {status:?}"
    );
}

#[test]
fn the_captured_stderr_is_printed_when_the_test_fails() {
    if var_os(DRIVER_VARIABLE).is_some() {
        let (_process, status) = complain_at_length().unwrap();
        assert_eq!(
            status.and_then(|status| status.code()),
            Some(1),
            "{DELIBERATE_FAILURE}"
        );
        return;
    }

    let (failed, printed) = run_failing_driver(TAIL_TEST).unwrap();

    assert!(
        failed && printed.contains(DELIBERATE_FAILURE),
        "the driver must fail on purpose, it printed {} bytes",
        printed.len()
    );
    assert_eq!(
        [BEYOND_THE_TAIL, WITHIN_THE_TAIL, LAST_LINE].map(|line| printed.contains(line)),
        [false, true, true],
        "a failing test must print the last 64 KiB of the child's standard error and nothing \
         older; found {BEYOND_THE_TAIL}, {WITHIN_THE_TAIL}, {LAST_LINE} as shown"
    );
}

#[test]
fn a_nested_session_gets_a_pipe_instead_of_the_tests_standard_error() {
    let directory = runtime_directory("t1120-").unwrap();
    let own = read_link("/proc/self/fd/2").unwrap();

    let session = start_stand_in(&directory, SESSION_THAT_NAMES_ITS_STANDARD_ERROR).unwrap();

    let given = session.socket_name();
    assert!(
        given.starts_with("pipe:") && Path::new(given) != own,
        "a nested session must write its standard error to a pipe of its own, got {given:?} \
         while the test's standard error is {own:?}"
    );
}

#[test]
fn a_session_that_never_announces_leaves_its_reason_in_the_failure() {
    if var_os(DRIVER_VARIABLE).is_some() {
        let directory = runtime_directory("t1120-").unwrap();
        let started = start_stand_in(&directory, SESSION_THAT_NEVER_ANNOUNCES);
        assert!(started.is_ok(), "{DELIBERATE_FAILURE}: {started:?}");
        return;
    }

    let (failed, printed) = run_failing_driver(SILENT_SESSION_TEST).unwrap();

    assert!(
        failed && printed.contains(REASON_FOR_SILENCE),
        "a session that fails to start must leave its standard error in the test's output, \
         got {printed:?}"
    );
}

#[test]
fn no_process_test_starts_openlde_outside_the_capturing_helper() {
    let files = files_of_every_tests_directory().unwrap();
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("session/tests/backend_choice.rs")),
        "the scan must reach the process tests"
    );

    let outside: Vec<_> = files
        .iter()
        .filter(|file| !file.ends_with("end_to_end_testing/tests/captured_output.rs"))
        .filter(|file| starts_openlde_outside_the_helper(file).unwrap())
        .collect();

    assert!(
        outside.is_empty(),
        "tests that start openlde or a nested session must use CapturedProcess or \
         NestedSession, found {outside:#?}"
    );
}

#[test]
fn a_grandchild_holding_standard_error_does_not_delay_the_test() {
    if var_os(DRIVER_VARIABLE).is_some() {
        drop_after_leaving_a_grandchild().unwrap();
        assert!(var_os(DRIVER_VARIABLE).is_none(), "{DELIBERATE_FAILURE}");
        return;
    }

    let (_, printed) = run_failing_driver(GRANDCHILD_TEST).unwrap();
    let process: u32 = number_after(&printed, "process=").unwrap();
    let grandchild: i32 = number_after(&printed, "grandchild=").unwrap();
    let milliseconds: u128 = number_after(&printed, "drop-milliseconds=").unwrap();
    let left_running = still_runs_after(grandchild, DROP_BOUND);
    if let Some(identifier) = Pid::from_raw(grandchild).filter(|_| left_running) {
        let _ = kill_process(identifier, Signal::KILL);
    }
    let own_result = printed.contains("code=Some(0)");
    let in_time = milliseconds < DROP_BOUND.as_millis();
    let named = printed.contains(&format!("process group {process}"))
        && printed.contains("standard error pipe");

    assert_eq!(
        (own_result, in_time, left_running, named),
        (true, true, false, true),
        "dropping a child that left a grandchild on its standard error must keep the child's \
         exit code 0, take under {DROP_BOUND:?} (took {milliseconds} ms), leave grandchild \
         {grandchild} not running and say that process group {process} still held the standard \
         error pipe; printed:\n{printed}"
    );
}

#[test]
fn every_spawned_command_in_test_code_sets_its_standard_error() {
    let own_sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = files_of_every_tests_directory().unwrap();
    files.extend(rust_files_under(&own_sources).unwrap());
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("src/nested_session.rs"))
            && files
                .iter()
                .any(|file| file.ends_with("session/tests/backend_choice.rs")),
        "the scan must reach the process tests and the sources of this crate"
    );

    let unset: Vec<_> = files
        .iter()
        .filter(|file| !file.ends_with("end_to_end_testing/src/captured_process.rs"))
        .flat_map(|file| spawns_without_standard_error(file).unwrap())
        .collect();

    assert!(
        unset.is_empty(),
        "every spawned command must go through CapturedProcess or set .stderr( in the same \
         statement, found {unset:#?}"
    );
}
