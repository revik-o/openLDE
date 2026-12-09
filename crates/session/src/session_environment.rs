use std::process::Command;
use std::thread::{Builder as ThreadBuilder, JoinHandle};

use bon::Builder;
use tracing::{info, warn};

use crate::resolved_backend::ResolvedBackend;

const PUBLISHER: &str = "dbus-update-activation-environment";
const PUBLISHER_THREAD_NAME: &str = "openlde-environment";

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

    pub fn publish(&self) -> Option<JoinHandle<()>> {
        self.publication().and_then(|command| {
            ThreadBuilder::new()
                .name(PUBLISHER_THREAD_NAME.to_owned())
                .spawn(move || run_publication(command))
                .inspect_err(|error| warn!("cannot start the {PUBLISHER} thread: {error}"))
                .ok()
        })
    }
}

fn run_publication(mut command: Command) {
    command
        .status()
        .map_err(|error| format!("cannot run {PUBLISHER}: {error}"))
        .and_then(|status| {
            status
                .success()
                .then_some(())
                .ok_or_else(|| format!("{PUBLISHER} failed: {status}"))
        })
        .map_or_else(|message| report_failure(&message), |()| report_success());
}

fn report_success() {
    info!("published the session environment");
}

fn report_failure(message: &str) {
    warn!("{message}");
}
