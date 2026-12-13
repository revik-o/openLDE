use std::io::Result as InputOutputResult;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use bon::Builder;
use rustix::process::{Pid, Signal, kill_process_group};

use crate::deadlines::{EXIT_DEADLINE, STANDARD_ERROR_DEADLINE};
use crate::group_guardian::GroupGuardian;
use crate::standard_error_tail::StandardErrorTail;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct CapturedProcess {
    child: Child,
    standard_error: Option<StandardErrorTail>,
    guardian: GroupGuardian,
}

impl CapturedProcess {
    pub fn start(command: &mut Command) -> InputOutputResult<Self> {
        Self::start_with_drain_delay(command, Duration::ZERO)
    }

    pub fn start_with_drain_delay(
        command: &mut Command,
        delay: Duration,
    ) -> InputOutputResult<Self> {
        let mut child = command.process_group(0).stderr(Stdio::piped()).spawn()?;
        let guardian = match GroupGuardian::start(Pid::from_child(&child)) {
            Ok(guardian) => guardian,
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };
        let standard_error = child
            .stderr
            .take()
            .map(|source| StandardErrorTail::drain_after(source, delay));
        Ok(Self::builder()
            .child(child)
            .maybe_standard_error(standard_error)
            .guardian(guardian)
            .build())
    }

    pub fn child(&mut self) -> &mut Child {
        &mut self.child
    }

    pub(crate) fn standard_error_text(&self) -> String {
        let Some(tail) = &self.standard_error else {
            return String::new();
        };
        let _ = tail.closes_within(EXIT_DEADLINE);
        tail.text()
    }
}

fn drain_finished(tail: &StandardErrorTail) -> bool {
    if tail.closes_within(STANDARD_ERROR_DEADLINE) {
        return true;
    }
    if tail.pipe_is_closed() {
        let _ = tail.closes_within(EXIT_DEADLINE);
        return true;
    }
    false
}

fn end_pipe_holders(tail: &StandardErrorTail, group: Pid) -> Option<String> {
    if drain_finished(tail) {
        return None;
    }
    let killed = kill_process_group(group, Signal::KILL).is_ok();
    let number = group.as_raw_nonzero();
    if !drain_finished(tail) {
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
        if let Some(tail) = &self.standard_error {
            let notice = end_pipe_holders(tail, Pid::from_child(&self.child));
            let text = tail.text();
            if !text.is_empty() {
                eprintln!("standard error of process {}:\n{text}", self.child.id());
            }
            if let Some(notice) = notice {
                eprintln!("{notice}");
            }
        }
        self.guardian.disarm();
    }
}
