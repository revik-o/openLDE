use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;

use bon::Builder;

use crate::captured_process::CapturedProcess;
use crate::deadlines::EXIT_DEADLINE;
use crate::nested_session_error::NestedSessionError;
use crate::process_exit::terminate_within;
use crate::process_waiting::wait_for_exit as wait_for_child_exit;
use crate::session_announcement::await_socket_name;

const ANNOUNCEMENT_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Builder, Debug)]
pub struct NestedSession {
    #[builder(into)]
    binary: PathBuf,
    #[builder(into)]
    host_socket: PathBuf,
    #[builder(into)]
    runtime_directory: PathBuf,
    #[builder(into, default)]
    socket_name: String,
    #[builder(skip)]
    process: Option<CapturedProcess>,
}

impl NestedSession {
    pub fn start(self) -> Result<Self, NestedSessionError> {
        let mut session = self;
        let socket_arguments =
            (!session.socket_name.is_empty()).then_some(["--socket", session.socket_name.as_str()]);
        let mut process = CapturedProcess::start(
            Command::new(&session.binary)
                .arg("--nested")
                .args(socket_arguments.into_iter().flatten())
                .env("XDG_RUNTIME_DIR", &session.runtime_directory)
                .env("XDG_STATE_HOME", session.runtime_directory.join("state"))
                .env("WAYLAND_DISPLAY", &session.host_socket)
                .env("LIBGL_ALWAYS_SOFTWARE", "1")
                .env("MESA_SHADER_CACHE_DISABLE", "true")
                .env_remove("WAYLAND_SOCKET")
                .env_remove("DISPLAY")
                .stdout(Stdio::piped()),
        )?;
        let output = process.child().stdout.take();
        session.process = Some(process);
        session.socket_name = output
            .ok_or(NestedSessionError::NoAnnouncement)
            .and_then(|output| await_socket_name(output, ANNOUNCEMENT_TIMEOUT))?;
        Ok(session)
    }

    pub fn socket_name(&self) -> &str {
        &self.socket_name
    }

    pub fn standard_error(&self) -> String {
        let Some(process) = &self.process else {
            return String::new();
        };
        process.standard_error_text()
    }

    pub fn terminate(&mut self) -> Result<ExitStatus, NestedSessionError> {
        let process = self
            .process
            .as_mut()
            .ok_or(NestedSessionError::NotRunning)?;
        terminate_within(process.child(), EXIT_DEADLINE)
    }

    pub fn wait_for_exit(&mut self, deadline: Duration) -> Result<ExitStatus, NestedSessionError> {
        let process = self
            .process
            .as_mut()
            .ok_or(NestedSessionError::NotRunning)?;
        wait_for_child_exit(process.child(), deadline)?.ok_or(NestedSessionError::TimedOut)
    }
}
