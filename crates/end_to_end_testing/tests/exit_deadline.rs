use std::fs::{Permissions, set_permissions, write};
use std::io::Result as InputOutputResult;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use openlde_end_to_end_testing::{EXIT_DEADLINE, NestedSession, runtime_directory};

const DEADLINE_THAT_FAILED_UNDER_LOAD: Duration = Duration::from_secs(2);
const SCHEDULING_MARGIN: Duration = Duration::from_secs(1);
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
