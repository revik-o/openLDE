use std::io::{Result as InputOutputResult, Write};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

use rustix::process::Pid;

const GUARDIAN_SCRIPT: &str =
    "IFS= read -r status; if [ \"$status\" != ok ]; then kill -KILL -\"$1\"; fi";

#[derive(Debug)]
pub(crate) struct GroupGuardian {
    child: Child,
}

impl GroupGuardian {
    pub(crate) fn start(group: Pid) -> InputOutputResult<Self> {
        let number = group.as_raw_nonzero().to_string();
        let child = Command::new("/bin/sh")
            .args(["-c", GUARDIAN_SCRIPT, "guardian", &number])
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self { child })
    }

    pub(crate) fn disarm(&mut self) {
        if let Some(mut input) = self.child.stdin.take() {
            let _ = input.write_all(b"ok\n");
        }
        let _ = self.child.wait();
    }
}
