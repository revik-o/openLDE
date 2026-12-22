use std::env::current_exe;
use std::fs::{create_dir_all, read_to_string, remove_dir_all, rename};
use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::{Path, PathBuf};
use std::time::Duration;

use bon::Builder;

use crate::expectation_check::{check_step, describe_step};
use crate::guest_report::{GuestReport, RESULTS_FILE};
use crate::machine_wait::await_report;
use crate::qemu_launch::QemuLaunch;
use crate::runtime_directory::runtime_directory;
use crate::scenario::Scenario;
use crate::scenario_staging::stage_build;
use crate::virtiofs_daemon::VirtiofsDaemon;

const BOOT_DEADLINE: Duration = Duration::from_secs(240);
const SERIAL_TAIL_LINES: usize = 30;
const PARTIAL_SUFFIX: &str = ".partial";

#[derive(Builder, Debug)]
pub struct ScenarioRunner {
    image: PathBuf,
    scenario_path: PathBuf,
    output_directory: PathBuf,
}

fn serial_tail(serial_log: &Path) -> String {
    let text = read_to_string(serial_log).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .skip(lines.len().saturating_sub(SERIAL_TAIL_LINES))
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

fn require_boot_files(image: &Path) -> InputOutputResult<()> {
    ["vmlinuz", "initrd"].iter().try_for_each(|name| {
        let sibling = image.with_file_name(name);
        sibling.is_file().then_some(()).ok_or_else(|| {
            InputOutputError::other(format!(
                "missing {}, rebuild the image with scripts/build_vm_image",
                sibling.display()
            ))
        })
    })
}

fn print_verdicts(scenario: &Scenario, report: &GuestReport) -> bool {
    let outcomes: Vec<bool> = scenario
        .steps
        .iter()
        .enumerate()
        .map(|step| {
            let description = describe_step(step.1);
            if step.0 >= report.completed_steps {
                println!("not run  {description}");
                return false;
            }
            let outcome = check_step(step, report, &scenario.theme);
            match &outcome {
                Ok(()) => println!("ok       {description}"),
                Err(reason) => println!("FAILED   {description}: {reason}"),
            }
            outcome.is_ok()
        })
        .collect();
    if let Some(failure) = &report.failure {
        println!("FAILED   {failure}");
    }
    report.failure.is_none() && outcomes.iter().all(|outcome| *outcome)
}

impl ScenarioRunner {
    pub fn run(&self) -> InputOutputResult<bool> {
        let text = read_to_string(&self.scenario_path)?;
        let scenario = Scenario::from_toml(&text)
            .map_err(|error| InputOutputError::other(error.to_string()))?;
        require_boot_files(&self.image)?;
        let report = self.boot(&scenario)?;
        self.publish_output()?;
        Ok(print_verdicts(&scenario, &report))
    }

    fn partial_directory(&self) -> PathBuf {
        let mut name = self.output_directory.clone().into_os_string();
        name.push(PARTIAL_SUFFIX);
        PathBuf::from(name)
    }

    fn prepare_output(&self) -> InputOutputResult<PathBuf> {
        let partial = self.partial_directory();
        if partial.exists() {
            remove_dir_all(&partial)?;
        }
        create_dir_all(&partial)?;
        partial.canonicalize()
    }

    fn publish_output(&self) -> InputOutputResult<()> {
        if self.output_directory.exists() {
            remove_dir_all(&self.output_directory)?;
        }
        rename(self.partial_directory(), &self.output_directory)
    }

    fn boot(&self, scenario: &Scenario) -> InputOutputResult<GuestReport> {
        let output_directory = self.prepare_output()?;
        let binaries = current_exe()?
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| InputOutputError::other("the runner has no directory"))?;
        let staging = binaries.join(format!("scenario-build-{}", scenario.name));
        stage_build(scenario, (&binaries, &self.scenario_path), &staging)?;
        let sockets = runtime_directory("openlde-vm-")?;
        let launch = QemuLaunch::builder()
            .image(self.image.clone())
            .serial_log(sockets.path().join("console.log"))
            .output_size(scenario.output)
            .build_socket(sockets.path().join("build.sock"))
            .output_socket(sockets.path().join("output.sock"))
            .build();
        let _build_daemon = VirtiofsDaemon::start(launch.build_socket(), &staging, true)?;
        let _output_daemon =
            VirtiofsDaemon::start(launch.output_socket(), &output_directory, false)?;
        Self::run_machine(&launch, &output_directory)
    }

    fn run_machine(launch: &QemuLaunch, output_directory: &Path) -> InputOutputResult<GuestReport> {
        let mut machine = launch.command().spawn()?;
        await_report(
            &mut machine,
            &output_directory.join(RESULTS_FILE),
            BOOT_DEADLINE,
        )
        .map_err(|error| {
            let serial = serial_tail(launch.serial_log());
            InputOutputError::new(error.kind(), format!("{error}\n{serial}"))
        })
    }
}
