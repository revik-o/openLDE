use std::fs::{read_to_string, rename, write};
use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::guest_report::{GuestReport, PARTIAL_RESULTS_FILE, RESULTS_FILE};
use crate::guest_session::GuestSession;
use crate::scenario::Scenario;
use crate::virtual_input_devices::VirtualInputDevices;

#[derive(Debug)]
pub struct GuestAgent {
    output_directory: PathBuf,
}

impl GuestAgent {
    pub fn new(output_directory: PathBuf) -> Self {
        Self { output_directory }
    }

    pub fn run(&self, scenario_path: &Path) -> InputOutputResult<()> {
        let text = read_to_string(scenario_path)?;
        let scenario = Scenario::from_toml(&text)
            .map_err(|error| InputOutputError::other(error.to_string()))?;
        let build_directory = scenario_path
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        let mut session = GuestSession::builder()
            .build_directory(build_directory)
            .output_directory(self.output_directory.clone())
            .theme(scenario.theme.clone())
            .input(VirtualInputDevices::create())
            .build();
        let mut report = GuestReport::builder().build();
        let outcome: InputOutputResult<()> =
            scenario.steps.iter().enumerate().try_for_each(|step| {
                session.perform(step, &mut report)?;
                report.completed_steps += 1;
                Ok(())
            });
        report.failure = outcome.err().map(|error| error.to_string());
        session.stop_all();
        let text = report.to_toml().map_err(InputOutputError::other)?;
        let partial = self.output_directory.join(PARTIAL_RESULTS_FILE);
        write(&partial, text)?;
        rename(partial, self.output_directory.join(RESULTS_FILE))
    }

    pub fn power_off(&self) -> InputOutputResult<()> {
        Command::new("systemctl")
            .arg("poweroff")
            .stderr(Stdio::null())
            .status()
            .map(drop)
    }
}
