use std::env::var_os;
use std::fs::{read_dir, read_to_string};
use std::hint::black_box;
use std::io::Result as IoResult;
use std::panic::{catch_unwind, take_hook};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::thread::{Builder as ThreadBuilder, sleep};
use std::time::{Duration, Instant};

use openlde_end_to_end_testing::TestBinaryRun;
use openlde_session::CrashReport;
use tempfile::tempdir;

const SLOW_BACKTRACE_FRAMES: u32 = 400_000;
const DEEP_STACK_BYTES: usize = 256 * 1024 * 1024;
const WRITER_HEAD_START: Duration = Duration::from_millis(20);
const SECOND_PANIC_LIMIT: Duration = Duration::from_millis(50);
const SECOND_PANIC_MESSAGE: &str = "crash-report-second-panic";
const SKIPPED_BACKTRACE: &str = "<not captured: an earlier backtrace was being resolved>";

fn report_paths(state_directory: &Path) -> Vec<PathBuf> {
    read_dir(state_directory.join("crashes"))
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect()
}

fn is_report_name(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("crash-"))
        .and_then(|name| name.strip_suffix(".txt"))
        .is_some_and(|time| !time.is_empty())
}

fn backtrace_section(contents: &str) -> String {
    contents
        .lines()
        .skip_while(|line| !line.to_lowercase().starts_with("backtrace"))
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
}

fn panic_below_frames(frames: u32, message: &str) -> u32 {
    assert!(frames > 0, "{message}");
    black_box(panic_below_frames(frames - 1, message))
}

fn panic_with_slow_backtrace() -> IoResult<bool> {
    let thread = ThreadBuilder::new()
        .stack_size(DEEP_STACK_BYTES)
        .spawn(|| panic_below_frames(SLOW_BACKTRACE_FRAMES, "crash-report-deep-panic"))?;
    Ok(thread.join().is_err())
}

fn panic_while_writer_is_busy(state_directory: &Path) -> IoResult<Duration> {
    CrashReport::builder()
        .state_directory(state_directory.to_path_buf())
        .build()
        .install_panic_hook();
    let first_panicked = panic_with_slow_backtrace()?;
    sleep(WRITER_HEAD_START);
    let started = Instant::now();
    let second_panicked = catch_unwind(|| panic_below_frames(0, SECOND_PANIC_MESSAGE)).is_err();
    let waited = started.elapsed();
    drop(take_hook());
    assert!(
        first_panicked && second_panicked,
        "both closures should have panicked"
    );
    Ok(waited)
}

fn run_in_own_process(test: &str, child_marker: &str) -> IoResult<Output> {
    TestBinaryRun::builder()
        .test_name(test)
        .marker_variable(child_marker)
        .include_ignored(true)
        .removed_environment(
            ["RUST_BACKTRACE", "RUST_LIB_BACKTRACE"]
                .map(String::from)
                .to_vec(),
        )
        .build()
        .run()
}

#[test]
fn second_panic_does_not_wait_for_symbol_resolution() {
    const CHILD_MARKER: &str = "OPENLDE_TEST_SECOND_PANIC_CHILD";
    if var_os(CHILD_MARKER).is_none() {
        let test = "second_panic_does_not_wait_for_symbol_resolution";
        let output = run_in_own_process(test, CHILD_MARKER).expect("child test should start");
        let report = String::from_utf8_lossy(&output.stdout);
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success() && report.contains("test result: ok. 1 passed;"),
            "the isolated test should run and pass: {report}\n{diagnostics}"
        );
        assert!(
            diagnostics.contains("crash-report-deep-panic"),
            "the child must start with Rust's default hook: {diagnostics}"
        );
        return;
    }

    let directory = tempdir().expect("temporary state directory should be created");
    let second = panic_while_writer_is_busy(directory.path()).expect("deep thread should start");
    assert!(
        second <= SECOND_PANIC_LIMIT,
        "the second panic's hook should return within {SECOND_PANIC_LIMIT:?}; it took {second:?}"
    );
    assert_both_reports_written(directory.path()).expect("read the crash reports");
}

fn assert_both_reports_written(state_directory: &Path) -> IoResult<()> {
    let paths = report_paths(state_directory);
    assert_eq!(
        paths.len(),
        2,
        "each panic should write its own report; found: {paths:?}"
    );
    let second_message = format!("message: {SECOND_PANIC_MESSAGE}\n");
    let reports = paths
        .into_iter()
        .map(read_to_string)
        .collect::<IoResult<Vec<_>>>()?;
    assert!(
        reports.iter().any(|contents| {
            contents.starts_with(&second_message)
                && backtrace_section(contents).starts_with(SKIPPED_BACKTRACE)
        }),
        "the second report must show that the writer held the symbol-resolution lock"
    );
    Ok(())
}

#[test]
fn panic_writes_report_with_backtrace_to_state_directory() {
    let directory = tempdir().expect("temporary state directory should be created");
    CrashReport::builder()
        .state_directory(directory.path().to_path_buf())
        .build()
        .install_panic_hook();
    let outcome = catch_unwind(|| panic!("crash-report-panic-marker"));
    drop(take_hook());
    assert!(outcome.is_err(), "the closure should have panicked");
    let paths = report_paths(directory.path());
    assert_eq!(
        paths.len(),
        1,
        "one panic should write one report under crashes/; found: {paths:?}"
    );
    assert!(
        paths.iter().all(|path| is_report_name(path)),
        "report should be named crash-<UTC time>.txt; found: {paths:?}"
    );
    let contents: String = paths
        .iter()
        .map(|path| read_to_string(path).expect("crash report should be readable text"))
        .collect();
    assert!(
        contents.contains("crash-report-panic-marker"),
        "report should name the panic message; got: {contents:?}"
    );
    assert!(
        backtrace_section(&contents).contains("catch_unwind"),
        "report should have a backtrace heading followed by the captured frames; got: {contents:?}"
    );
}
