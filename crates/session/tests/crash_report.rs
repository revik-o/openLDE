use std::fs::{read_dir, read_to_string};
use std::panic::{catch_unwind, take_hook};
use std::path::{Path, PathBuf};

use openlde_session::CrashReport;
use tempfile::tempdir;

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
