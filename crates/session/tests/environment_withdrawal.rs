use std::ffi::OsStr;
use std::fs::{Metadata, metadata};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use openlde_session::PublishedEnvironment;
use tempfile::tempdir;

const SHORTEST_WAIT_FOR_PUBLISHER: Duration = Duration::from_millis(500);
const LONGEST_EXIT_DELAY: Duration = Duration::from_millis(1500);
const SLOW_PUBLICATION: &str = "sleep 0.2 && touch \"$1\"";
const SLOW_WITHDRAWAL: &str = "sleep 0.1 && : > \"$1\"";
const LOADED_EXIT_SECOND: Duration = Duration::from_millis(1150);

fn command(program: &str, arguments: &[&OsStr]) -> Command {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn touch(path: &Path) -> Command {
    command("touch", &[path.as_os_str()])
}

fn shell(script: &str, marker: &Path) -> Command {
    command(
        "sh",
        &[
            OsStr::new("-c"),
            OsStr::new(script),
            OsStr::new("sh"),
            marker.as_os_str(),
        ],
    )
}

fn modified(path: &Path) -> Option<SystemTime> {
    metadata(path)
        .as_ref()
        .ok()
        .and_then(|data: &Metadata| data.modified().ok())
}

#[test]
fn hung_publisher_delays_exit_at_most_one_second() {
    let published = PublishedEnvironment::builder()
        .publication(command("sleep", &[OsStr::new("30")]))
        .withdrawal(command("true", &[]))
        .build()
        .start();

    let exit_started = Instant::now();
    drop(published);
    let delay = exit_started.elapsed();

    assert!(
        delay >= SHORTEST_WAIT_FOR_PUBLISHER,
        "dropping the guard must wait for a publisher that is still running, returned after {delay:?}"
    );
    assert!(
        delay <= LONGEST_EXIT_DELAY,
        "a hung publisher must delay the exit by at most one second, dropping the guard took {delay:?}"
    );
}

#[test]
fn hung_publisher_still_leaves_the_withdrawal_time_to_finish() {
    let directory = tempdir().unwrap();
    let withdrawal_finished = directory.path().join("withdrawn");
    let published = PublishedEnvironment::builder()
        .publication(command("sleep", &[OsStr::new("5")]))
        .withdrawal(shell(SLOW_WITHDRAWAL, &withdrawal_finished))
        .build()
        .start();

    let exit_started = Instant::now();
    drop(published);
    let delay = exit_started.elapsed();

    assert!(
        withdrawal_finished.exists(),
        "a hung publisher must leave a 100 ms withdrawal time to finish, {} is missing after a drop of {delay:?}",
        withdrawal_finished.display()
    );
    assert!(
        delay <= LOADED_EXIT_SECOND,
        "publisher wait and withdrawal together must fit in one second, measured with a bound of \
         {LOADED_EXIT_SECOND:?}, dropping the guard took {delay:?}"
    );
}

#[test]
fn withdrawal_runs_when_the_session_panics() {
    let directory = tempdir().unwrap();
    let withdrawn = directory.path().join("withdrawn");
    let published = PublishedEnvironment::builder()
        .publication(command("true", &[]))
        .withdrawal(touch(&withdrawn))
        .build()
        .start();

    let outcome = catch_unwind(AssertUnwindSafe(move || {
        let _alive_during_the_session = published;
        panic!("the session panics while its environment is published");
    }));

    assert!(outcome.is_err(), "the session closure must have panicked");
    assert!(
        withdrawn.exists(),
        "a panic while the guard is alive must still run the withdrawal, {} is missing",
        withdrawn.display()
    );
}

#[test]
fn withdrawal_follows_a_finished_publication() {
    let directory = tempdir().unwrap();
    let publication_marker = directory.path().join("published");
    let withdrawal_marker = directory.path().join("withdrawn");
    let publication = shell(SLOW_PUBLICATION, &publication_marker);
    let withdrawal = command(
        "cp",
        &[
            publication_marker.as_os_str(),
            withdrawal_marker.as_os_str(),
        ],
    );
    let published = PublishedEnvironment::builder()
        .publication(publication)
        .withdrawal(withdrawal)
        .build()
        .start();

    drop(published);

    assert!(
        withdrawal_marker.exists(),
        "the withdrawal must run once the publication has ended, it copies the publication's marker and {} is missing",
        withdrawal_marker.display()
    );
    let published_at = modified(&publication_marker);
    let withdrawn_at = modified(&withdrawal_marker);
    assert!(
        published_at <= withdrawn_at,
        "the publication's marker must be older than the withdrawal's, got {published_at:?} and {withdrawn_at:?}"
    );
}
