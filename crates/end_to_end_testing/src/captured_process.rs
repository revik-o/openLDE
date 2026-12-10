use std::io::Result as InputOutputResult;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

use rustix::process::{Pid, Signal, kill_process_group};

use crate::deadlines::STANDARD_ERROR_DEADLINE;
use crate::standard_error_tail::StandardErrorTail;

#[derive(Debug)]
pub struct CapturedProcess {
    child: Child,
    standard_error: Option<StandardErrorTail>,
}

impl CapturedProcess {
    pub fn start(command: &mut Command) -> InputOutputResult<Self> {
        let mut child = command.process_group(0).stderr(Stdio::piped()).spawn()?;
        let standard_error = child.stderr.take().map(StandardErrorTail::drain);
        Ok(Self {
            child,
            standard_error,
        })
    }

    pub fn child(&mut self) -> &mut Child {
        &mut self.child
    }
}

fn end_pipe_holders(tail: &StandardErrorTail, group: Pid) -> Option<String> {
    if tail.closes_within(STANDARD_ERROR_DEADLINE) {
        return None;
    }
    let killed = kill_process_group(group, Signal::KILL).is_ok();
    let number = group.as_raw_nonzero();
    if !tail.closes_within(STANDARD_ERROR_DEADLINE) {
        return Some(format!(
            "a process outside process group {number} still holds the standard error pipe"
        ));
    }
    killed.then(|| format!("process group {number} still held the standard error pipe; killed"))
}

impl Drop for CapturedProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let Some(tail) = &self.standard_error else {
            return;
        };
        let notice = end_pipe_holders(tail, Pid::from_child(&self.child));
        let text = tail.text();
        if !text.is_empty() {
            eprintln!("standard error of process {}:\n{text}", self.child.id());
        }
        if let Some(notice) = notice {
            eprintln!("{notice}");
        }
    }
}
