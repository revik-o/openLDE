use std::process::{Command, ExitStatus};
use std::thread::{Builder as ThreadBuilder, JoinHandle, sleep};
use std::time::{Duration, Instant};

use bon::Builder;
use tracing::{info, warn};

use crate::bounded_command::{POLL_INTERVAL, run_bounded};

const PUBLISHER_THREAD_NAME: &str = "openlde-environment";
const PUBLICATION_LIMIT: Duration = Duration::from_secs(5);
const EXIT_LIMIT: Duration = Duration::from_secs(1);
const PUBLISHER_WAIT_LIMIT: Duration = Duration::from_millis(600);
const SHORTEST_WITHDRAWAL_LIMIT: Duration = Duration::from_millis(200);

#[derive(Builder, Debug)]
pub struct PublishedEnvironment {
    #[builder(required, with = Some)]
    publication: Option<Command>,
    withdrawal: Command,
    #[builder(skip)]
    publisher: Option<JoinHandle<()>>,
}

impl PublishedEnvironment {
    pub fn start(mut self) -> Option<Self> {
        self.publisher = self.publication.take().and_then(spawn_publisher);
        self.publisher.is_some().then_some(self)
    }
}

impl Drop for PublishedEnvironment {
    fn drop(&mut self) {
        if let Some(publisher) = self.publisher.take() {
            let exit_started = Instant::now();
            await_publisher(publisher, exit_started + PUBLISHER_WAIT_LIMIT);
            let time_left = EXIT_LIMIT.saturating_sub(exit_started.elapsed());
            run_reported(
                &mut self.withdrawal,
                time_left.max(SHORTEST_WITHDRAWAL_LIMIT),
                "withdrew the session environment",
            );
        }
    }
}

fn spawn_publisher(mut publication: Command) -> Option<JoinHandle<()>> {
    ThreadBuilder::new()
        .name(PUBLISHER_THREAD_NAME.to_owned())
        .spawn(move || {
            run_reported(
                &mut publication,
                PUBLICATION_LIMIT,
                "published the session environment",
            );
        })
        .inspect_err(|error| warn!("cannot start the {PUBLISHER_THREAD_NAME} thread: {error}"))
        .ok()
}

fn await_publisher(publisher: JoinHandle<()>, deadline: Instant) {
    while !publisher.is_finished() && Instant::now() < deadline {
        sleep(POLL_INTERVAL);
    }
    if !publisher.is_finished() {
        report_unfinished_publisher();
    } else if publisher.join().is_err() {
        report_panicked_publisher();
    }
}

fn run_reported(command: &mut Command, limit: Duration, success: &str) {
    run_bounded(command, limit)
        .and_then(require_success)
        .map_or_else(
            |message| report_failure(command, &message),
            |()| report_success(success),
        );
}

fn require_success(status: ExitStatus) -> Result<(), String> {
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("failed: {status}"))
}

fn report_success(message: &str) {
    info!("{message}");
}

fn report_failure(command: &Command, message: &str) {
    warn!("{} {message}", command.get_program().to_string_lossy());
}

fn report_unfinished_publisher() {
    warn!("the session environment is still being published, withdrawing it anyway");
}

fn report_panicked_publisher() {
    warn!("the environment publisher panicked");
}
