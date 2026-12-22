use std::io::Result as InputOutputResult;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crate::path_wait::wait_for_path;

const DAEMON_PROGRAM: &str = "/usr/libexec/virtiofsd";
const SOCKET_DEADLINE: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub(crate) struct VirtiofsDaemon {
    child: Child,
}

impl VirtiofsDaemon {
    pub(crate) fn start(
        socket_path: &Path,
        shared_directory: &Path,
        read_only: bool,
    ) -> InputOutputResult<Self> {
        let mut command = Command::new(DAEMON_PROGRAM);
        command
            .arg(format!("--socket-path={}", socket_path.display()))
            .arg(format!("--shared-dir={}", shared_directory.display()))
            .arg("--sandbox=none")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit());
        if read_only {
            command.arg("--readonly");
        }
        let daemon = Self {
            child: command.spawn()?,
        };
        wait_for_path(socket_path, SOCKET_DEADLINE, "the virtiofsd socket")?;
        Ok(daemon)
    }
}

impl Drop for VirtiofsDaemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
