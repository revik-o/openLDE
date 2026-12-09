use std::process::{Command, ExitStatus};
use std::thread::{Builder as ThreadBuilder, JoinHandle};
use std::time::Duration;

use bon::Builder;
use tracing::{info, warn};

use crate::bounded_command::run_bounded;
use crate::resolved_backend::ResolvedBackend;

const PUBLISHER: &str = "dbus-update-activation-environment";
const PUBLISHER_THREAD_NAME: &str = "openlde-environment";
const WITHDRAWER: &str = "systemctl";
const PUBLICATION_LIMIT: Duration = Duration::from_secs(5);
const WITHDRAWAL_LIMIT: Duration = Duration::from_secs(1);

#[derive(Builder, Clone, Debug, Eq, PartialEq)]
pub struct SessionEnvironment {
    #[builder(into)]
    wayland_display: String,
    #[builder(default = ResolvedBackend::Nested)]
    backend: ResolvedBackend,
}

impl SessionEnvironment {
    pub fn variables(&self) -> Vec<(&'static str, String)> {
        vec![
            ("WAYLAND_DISPLAY", self.wayland_display.clone()),
            ("XDG_CURRENT_DESKTOP", "openLDE".to_owned()),
            ("XDG_SESSION_TYPE", "wayland".to_owned()),
            ("XDG_SESSION_DESKTOP", "openlde".to_owned()),
        ]
    }

    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command.envs(self.variables());
        command
    }

    pub fn publication(&self) -> Option<Command> {
        (self.backend == ResolvedBackend::Drm).then(|| {
            let mut command = self.command(PUBLISHER);
            command
                .arg("--systemd")
                .args(self.variables().into_iter().map(|(name, _)| name));
            command
        })
    }

    pub fn withdrawal(&self) -> Option<Command> {
        (self.backend == ResolvedBackend::Drm).then(|| {
            let mut command = Command::new(WITHDRAWER);
            command
                .args(["--user", "unset-environment"])
                .args(self.variables().into_iter().map(|(name, _)| name));
            command
        })
    }

    pub fn publish(&self) -> Option<JoinHandle<()>> {
        self.publication().and_then(|command| {
            ThreadBuilder::new()
                .name(PUBLISHER_THREAD_NAME.to_owned())
                .spawn(move || run_publication(command))
                .inspect_err(|error| warn!("cannot start the {PUBLISHER} thread: {error}"))
                .ok()
        })
    }

    pub fn withdraw(&self) {
        if let Some(command) = self.withdrawal() {
            report_outcome(
                "withdrew the session environment",
                WITHDRAWER,
                run_bounded(command, WITHDRAWAL_LIMIT),
            );
        }
    }
}

fn run_publication(command: Command) {
    report_outcome(
        "published the session environment",
        PUBLISHER,
        run_bounded(command, PUBLICATION_LIMIT),
    );
}

fn report_outcome(success: &str, program: &str, outcome: Result<ExitStatus, String>) {
    outcome
        .and_then(|status| {
            status
                .success()
                .then_some(())
                .ok_or_else(|| format!("failed: {status}"))
        })
        .map_or_else(
            |message| report_failure(program, &message),
            |()| report_success(success),
        );
}

fn report_success(message: &str) {
    info!("{message}");
}

fn report_failure(program: &str, message: &str) {
    warn!("{program} {message}");
}
