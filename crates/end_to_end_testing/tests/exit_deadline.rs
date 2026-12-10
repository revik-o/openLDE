use std::fs::{Permissions, read_dir, read_to_string, set_permissions, write};
use std::io::Result as InputOutputResult;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use openlde_end_to_end_testing::{EXIT_DEADLINE, NestedSession, runtime_directory};

const DEADLINE_THAT_FAILED_UNDER_LOAD: Duration = Duration::from_secs(2);
const SCHEDULING_MARGIN: Duration = Duration::from_secs(1);
const SHARED_DEADLINES: [&str; 2] = ["EXIT_DEADLINE", "OPEN_WINDOW_DEADLINE"];
const WAITED_FOR: [&str; 3] = ["EVENT", "WINDOW", "MAPPING"];
const WAIT_BOUNDS: [&str; 3] = ["TIMEOUT", "DEADLINE", "WAIT"];
const STAND_IN_SESSION: &str = r"#!/bin/sh
trap 'sleep EXIT_DELAY; exit 0' TERM
echo WAYLAND_DISPLAY=stand-in
while :; do sleep 0.05; done
";

fn write_stand_in(directory: &Path, exit_delay: Duration) -> InputOutputResult<PathBuf> {
    let path = directory.join("slow_to_exit");
    let delay = exit_delay.as_secs_f64().to_string();
    write(&path, STAND_IN_SESSION.replace("EXIT_DELAY", &delay))?;
    set_permissions(&path, Permissions::from_mode(0o700))?;
    Ok(path)
}

fn rust_files_under(directory: &Path) -> InputOutputResult<Vec<PathBuf>> {
    read_dir(directory)?.try_fold(Vec::new(), |mut files, entry| {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(rust_files_under(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
        Ok(files)
    })
}

fn files_of_every_tests_directory(crates: &Path) -> InputOutputResult<Vec<PathBuf>> {
    read_dir(crates)?.try_fold(Vec::new(), |mut files, entry| {
        let tests = entry?.path().join("tests");
        if tests.is_dir() {
            files.extend(rust_files_under(&tests)?);
        }
        Ok(files)
    })
}

fn bounds_an_event_or_window_wait(name: &str) -> bool {
    let words: Vec<_> = name.split('_').collect();
    words.iter().any(|word| WAITED_FOR.contains(word))
        && words.last().is_some_and(|word| WAIT_BOUNDS.contains(word))
}

fn own_wait(statement: &str) -> Option<&str> {
    let (declaration, value) = statement.split_once(": Duration =")?;
    let name = declaration.rsplit_once("const ")?.1.trim();
    let shared = SHARED_DEADLINES
        .iter()
        .any(|deadline| value.contains(deadline));
    (bounds_an_event_or_window_wait(name) && !shared).then_some(name)
}

fn own_waits_in(file: &Path) -> InputOutputResult<Vec<String>> {
    Ok(read_to_string(file)?
        .split(';')
        .filter_map(own_wait)
        .map(|name| format!("{}: {name}", file.display()))
        .collect())
}

#[test]
fn no_test_support_module_declares_its_own_event_timeout() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let files = files_of_every_tests_directory(&crates).unwrap();
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("compositor/tests/clipboard_support/mod.rs")),
        "the scan must reach the test support modules"
    );

    let own: Vec<_> = files
        .iter()
        .flat_map(|file| own_waits_in(file).unwrap())
        .collect();

    assert!(
        own.is_empty(),
        "event and window waits must use the shared deadlines, found {own:#?}"
    );
}

#[test]
fn exit_deadline_comes_from_one_constant_shared_by_every_process_test() {
    assert!(
        EXIT_DEADLINE >= DEADLINE_THAT_FAILED_UNDER_LOAD * 2,
        "exits took more than {DEADLINE_THAT_FAILED_UNDER_LOAD:?} under load, so twice the \
         measured maximum is at least double that, got an exit deadline of {EXIT_DEADLINE:?}"
    );
    let exit_delay = EXIT_DEADLINE.saturating_sub(SCHEDULING_MARGIN);
    let directory = runtime_directory("t1111-exit").unwrap();
    let mut session = NestedSession::builder()
        .binary(write_stand_in(directory.path(), exit_delay).unwrap())
        .host_socket(directory.path().join("host"))
        .runtime_directory(directory.path())
        .build()
        .start()
        .unwrap();

    let outcome = session.terminate().map(|status| status.code());

    assert!(
        matches!(outcome, Ok(Some(0))),
        "terminate must wait for the shared exit deadline of {EXIT_DEADLINE:?}, a session that \
         exits {exit_delay:?} after SIGTERM gave {outcome:?}"
    );
}
