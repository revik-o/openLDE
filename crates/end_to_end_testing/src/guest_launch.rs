use std::fs::File;
use std::io::Result as InputOutputResult;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use bon::Builder;

#[derive(Builder)]
pub(crate) struct GuestLaunch {
    build_directory: PathBuf,
    output_directory: PathBuf,
    application: String,
    display: Option<String>,
}

impl GuestLaunch {
    fn program(&self) -> PathBuf {
        let built = self.build_directory.join(&self.application);
        if built.exists() {
            built
        } else {
            PathBuf::from(&self.application)
        }
    }

    pub(crate) fn spawn(&self) -> InputOutputResult<Child> {
        let log = File::create(
            self.output_directory
                .join(format!("{}.log", self.application)),
        )?;
        let mut command = Command::new(self.program());
        command
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log);
        if let Some(display) = &self.display {
            command.env("WAYLAND_DISPLAY", display);
        }
        command.spawn()
    }
}
