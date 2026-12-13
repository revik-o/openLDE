use std::env::current_exe;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Result as InputOutputResult};
use std::path::PathBuf;
use std::process::{ChildStdout, Command, Output, Stdio};
use std::sync::mpsc::channel;
use std::thread::spawn;
use std::time::Duration;

use bon::Builder;

use crate::captured_process::CapturedProcess;

#[derive(Builder, Debug)]
pub struct TestBinaryRun {
    #[builder(into)]
    test_name: Option<String>,
    #[builder(into)]
    marker_variable: String,
    #[builder(into, default = OsString::from("1"))]
    marker_value: OsString,
    #[builder(default)]
    include_ignored: bool,
    #[builder(default)]
    single_threaded: bool,
    #[builder(default)]
    environment: Vec<(String, OsString)>,
    #[builder(default)]
    removed_environment: Vec<String>,
    #[builder(into)]
    working_directory: Option<PathBuf>,
    #[builder(default)]
    wrapper: Vec<String>,
    #[builder(default)]
    pipe_standard_input: bool,
}

impl TestBinaryRun {
    pub fn run(&self) -> InputOutputResult<Output> {
        self.command()?.output()
    }

    pub fn announced_path(&self, announcement: &str) -> InputOutputResult<Option<PathBuf>> {
        let output = self.run()?;
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.split_once(announcement))
            .map(|(_, path)| PathBuf::from(path)))
    }

    pub fn start(&self) -> InputOutputResult<CapturedProcess> {
        CapturedProcess::start(self.command()?.stdout(Stdio::piped()))
    }

    pub fn read_announced_line(
        output: ChildStdout,
        announcement: &str,
        deadline: Duration,
    ) -> Option<String> {
        let announcement = announcement.to_owned();
        let (sender, receiver) = channel();
        spawn(move || {
            let mut lines = BufReader::new(output).lines().map_while(Result::ok);
            if let Some(found) = lines.find(|line| line.contains(&announcement)) {
                let _ = sender.send(found);
            }
        });
        receiver.recv_timeout(deadline).ok()
    }

    fn command(&self) -> InputOutputResult<Command> {
        let executable = current_exe()?.into_os_string();
        let mut words = self.wrapper.iter().map(OsString::from).chain([executable]);
        let mut command = Command::new(words.next().unwrap_or_default());
        command
            .args(words)
            .args(self.test_arguments())
            .stderr(Stdio::piped());
        self.configure(&mut command);
        Ok(command)
    }

    fn test_arguments(&self) -> impl Iterator<Item = &str> {
        self.test_name
            .iter()
            .flat_map(|name| [name.as_str(), "--exact"])
            .chain(["--nocapture"])
            .chain(self.include_ignored.then_some("--include-ignored"))
            .chain(self.single_threaded.then_some("--test-threads=1"))
    }

    fn configure(&self, command: &mut Command) {
        self.removed_environment.iter().for_each(|name| {
            command.env_remove(name);
        });
        command
            .envs(self.environment.iter().map(|(name, value)| (name, value)))
            .env(&self.marker_variable, &self.marker_value);
        if let Some(directory) = &self.working_directory {
            command.current_dir(directory);
        }
        if self.pipe_standard_input {
            command.stdin(Stdio::piped());
        }
    }
}
