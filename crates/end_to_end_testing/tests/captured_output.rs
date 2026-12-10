mod test_sources;

use std::env::{current_exe, var_os};
use std::fs::{read_link, read_to_string};
use std::io::Result as InputOutputResult;
use std::path::Path;
use std::process::{Command, ExitStatus};

use openlde_end_to_end_testing::{
    CapturedProcess, EXIT_DEADLINE, NestedSession, NestedSessionError, runtime_directory,
    wait_for_exit,
};
use tempfile::TempDir;
use test_sources::files_of_every_tests_directory;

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
