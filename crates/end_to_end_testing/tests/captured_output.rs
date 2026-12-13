mod captured_process_support;
mod spawn_statements;
mod test_sources;

use std::env::{var, var_os};
use std::fs::{read_link, read_to_string};
use std::io::Result as InputOutputResult;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use captured_process_support::{
    BEYOND_THE_TAIL, CLOSED_BEFORE_DRAIN_LINE, CapturedGroup, DELIBERATE_FAILURE, DRIVER_VARIABLE,
    LAST_LINE, OUTSIDER_MODE, REASON_FOR_SILENCE, SESSION_THAT_NAMES_ITS_STANDARD_ERROR,
    SESSION_THAT_NEVER_ANNOUNCES, SLOW_DRAIN_MODE, TEN_MEBIBYTES_TO_STANDARD_ERROR,
    WITHIN_THE_TAIL, complain_at_length, drop_after_leaving_a_grandchild, drop_with_slow_drain,
    kill_if_running, number_after, process_group_of, run_captured_long_sleep, run_failing_driver,
    run_failing_driver_with_mode, run_slow_drain_driver, spawn_interruptible_driver,
    start_stand_in, still_runs_after,
};
use openlde_end_to_end_testing::{
    CapturedProcess, EXIT_DEADLINE, OPEN_WINDOW_DEADLINE, TestBinaryRun, runtime_directory,
    wait_for_exit,
};
use rustix::process::{Pid, Signal, kill_process_group};
use spawn_statements::spawns_without_standard_error;
use test_sources::{files_of_every_tests_directory, rust_files_under};

const TAIL_TEST: &str = "the_captured_stderr_is_printed_when_the_test_fails";
const SILENT_SESSION_TEST: &str = "a_session_that_never_announces_leaves_its_reason_in_the_failure";
const INTERRUPT_TEST: &str = "an_interrupted_test_binary_leaves_no_captured_process_running";
const SLOW_DRAIN_TEST: &str = "a_slow_drain_of_a_closed_pipe_is_not_reported_as_a_holder";
const SLOW_DRAIN_OUTPUT_TEST: &str = "a_slow_drain_of_a_closed_pipe_still_prints_its_output";
const STARTS_OPENLDE: [&str; 2] = ["CARGO_BIN_EXE_openlde", "LIBGL_ALWAYS_SOFTWARE"];
const STARTS_OUTSIDE_THE_HELPER: [&str; 2] = [".spawn()", ".status()"];
const GRANDCHILD_TEST: &str = "a_grandchild_holding_standard_error_does_not_delay_the_test";
const DROP_BOUND: Duration = Duration::from_secs(1);

fn starts_openlde_outside_the_helper(file: &Path) -> InputOutputResult<bool> {
    let source = read_to_string(file)?;
    Ok(STARTS_OPENLDE.iter().any(|mark| source.contains(mark))
        && STARTS_OUTSIDE_THE_HELPER
            .iter()
            .any(|call| source.contains(call)))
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
    kill_if_running(grandchild);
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

#[test]
fn an_interrupted_test_binary_leaves_no_captured_process_running() {
    if var_os(DRIVER_VARIABLE).is_some() {
        run_captured_long_sleep().unwrap();
        return;
    }

    let mut process = spawn_interruptible_driver(INTERRUPT_TEST).unwrap();
    let driver = process.child();
    let driver_group = Pid::from_child(driver);
    let output = driver.stdout.take().unwrap();
    let announced =
        TestBinaryRun::read_announced_line(output, "captured=", OPEN_WINDOW_DEADLINE).unwrap();
    let captured: i32 = number_after(&announced, "captured=").unwrap();
    let grandchild: i32 = number_after(&announced, "grandchild=").unwrap();
    let group = process_group_of(captured).unwrap();
    let tracked = CapturedGroup::builder()
        .captured(captured)
        .grandchild(grandchild)
        .group(group)
        .build();

    kill_process_group(driver_group, Signal::INT).unwrap();
    let driver_exited = wait_for_exit(driver, EXIT_DEADLINE).unwrap().is_some();
    if !driver_exited {
        let _ = driver.kill();
        let _ = driver.wait();
    }
    let (captured_alive, grandchild_alive, group_alive) = tracked.still_alive_after(EXIT_DEADLINE);
    tracked.kill_remaining();

    assert_eq!(
        (driver_exited, captured_alive, grandchild_alive, group_alive),
        (true, false, false, false),
        "sending SIGINT to a test binary must end its captured process {captured}, grandchild \
         {grandchild} and process group {group} within {EXIT_DEADLINE:?}"
    );
}

#[test]
fn a_slow_drain_of_a_closed_pipe_is_not_reported_as_a_holder() {
    if let Ok(mode) = var(DRIVER_VARIABLE)
        && run_slow_drain_driver(&mode).unwrap()
    {
        assert!(var_os(DRIVER_VARIABLE).is_none(), "{DELIBERATE_FAILURE}");
        return;
    }

    let (closed_failed, closed_printed) =
        run_failing_driver_with_mode(SLOW_DRAIN_TEST, SLOW_DRAIN_MODE).unwrap();
    let (outsider_failed, outsider_printed) =
        run_failing_driver_with_mode(SLOW_DRAIN_TEST, OUTSIDER_MODE).unwrap();
    let outsider: i32 = number_after(&outsider_printed, "outsider=").unwrap();
    let outsider_group: u32 = number_after(&outsider_printed, "process=").unwrap();
    kill_if_running(outsider);

    assert!(
        closed_failed
            && closed_printed.contains(DELIBERATE_FAILURE)
            && closed_printed.contains("code=Some(0)"),
        "the slow-drain driver must exit cleanly and fail on purpose, printed:\n{closed_printed}"
    );
    assert!(
        !closed_printed.contains("standard error pipe"),
        "a closed pipe whose drain did not finish within the wait must report no holder, \
         printed:\n{closed_printed}"
    );
    assert!(
        outsider_failed
            && outsider_printed.contains(&format!("outside process group {outsider_group}"))
            && outsider_printed.contains("standard error pipe"),
        "a process outside process group {outsider_group} holding the pipe open must still be \
         reported, printed:\n{outsider_printed}"
    );
}

#[test]
fn a_slow_drain_of_a_closed_pipe_still_prints_its_output() {
    if var(DRIVER_VARIABLE).as_deref() == Ok(SLOW_DRAIN_MODE) {
        drop_with_slow_drain().unwrap();
        assert!(var_os(DRIVER_VARIABLE).is_none(), "{DELIBERATE_FAILURE}");
        return;
    }

    let (failed, printed) =
        run_failing_driver_with_mode(SLOW_DRAIN_OUTPUT_TEST, SLOW_DRAIN_MODE).unwrap();

    assert!(
        failed && printed.contains(DELIBERATE_FAILURE) && printed.contains("code=Some(0)"),
        "the slow-drain driver must exit cleanly and fail on purpose, printed:\n{printed}"
    );
    assert!(
        printed.contains(CLOSED_BEFORE_DRAIN_LINE),
        "dropping a closed pipe whose drain started late must still print \
         {CLOSED_BEFORE_DRAIN_LINE:?}, printed:\n{printed}"
    );
}
