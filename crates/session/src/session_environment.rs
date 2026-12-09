use std::process::Command;

use bon::Builder;

use crate::published_environment::PublishedEnvironment;
use crate::resolved_backend::ResolvedBackend;

const PUBLISHER: &str = "dbus-update-activation-environment";
const WITHDRAWER: &str = "systemctl";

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

    pub fn publish(&self) -> Option<PublishedEnvironment> {
        self.publication()
            .zip(self.withdrawal())
            .and_then(|(publication, withdrawal)| {
                PublishedEnvironment::builder()
                    .publication(publication)
                    .withdrawal(withdrawal)
                    .build()
                    .start()
            })
    }
}
