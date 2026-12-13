use std::io::Error as InputOutputError;
use std::process::{Child, ExitStatus};
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process};

use crate::nested_session_error::NestedSessionError;
use crate::process_waiting::wait_for_exit;

pub(crate) fn terminate_within(
    process: &mut Child,
    timeout: Duration,
) -> Result<ExitStatus, NestedSessionError> {
    if let Some(status) = process.try_wait()? {
        return Ok(status);
    }
    kill_process(Pid::from_child(process), Signal::TERM).map_err(InputOutputError::from)?;
    wait_for_exit(process, timeout)?.ok_or(NestedSessionError::TimedOut)
}
