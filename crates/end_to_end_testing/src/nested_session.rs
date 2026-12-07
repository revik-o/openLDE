use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Duration;

use bon::Builder;

use crate::nested_session_error::NestedSessionError;
use crate::process_exit::terminate_within;
use crate::session_announcement::await_socket_name;

const ANNOUNCEMENT_TIMEOUT: Duration = Duration::from_secs(20);
const TERMINATE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Builder, Debug)]
pub struct NestedSession {
    #[builder(into)]
    binary: PathBuf,
    #[builder(into)]
    host_socket: PathBuf,
    #[builder(into)]
    runtime_directory: PathBuf,
    #[builder(skip)]
    socket_name: String,
    #[builder(skip)]
    process: Option<Child>,
}

impl NestedSession {
    pub fn start(self) -> Result<Self, NestedSessionError> {
        let mut session = self;
        let mut process = session.command().spawn()?;
        let output = process.stdout.take();
        session.process = Some(process);
        session.socket_name = output
            .ok_or(NestedSessionError::NoAnnouncement)
            .and_then(|output| await_socket_name(output, ANNOUNCEMENT_TIMEOUT))?;
        Ok(session)
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.binary);
        command
            .arg("--nested")
            .env("XDG_RUNTIME_DIR", &self.runtime_directory)
            .env("XDG_STATE_HOME", self.runtime_directory.join("state"))
            .env("WAYLAND_DISPLAY", &self.host_socket)
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .env("MESA_SHADER_CACHE_DISABLE", "true")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DISPLAY")
            .stdout(Stdio::piped());
        command
    }

    pub fn socket_name(&self) -> &str {
        &self.socket_name
    }

    pub fn terminate(&mut self) -> Result<ExitStatus, NestedSessionError> {
        let process = self
            .process
            .as_mut()
            .ok_or(NestedSessionError::NotRunning)?;
        terminate_within(process, TERMINATE_TIMEOUT)
    }
}

impl Drop for NestedSession {
    fn drop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            let _ = process.wait();
        }
    }
}
