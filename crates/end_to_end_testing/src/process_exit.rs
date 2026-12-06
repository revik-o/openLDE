use std::io::Error as InputOutputError;
use std::process::{Child, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};

use crate::nested_session_error::NestedSessionError;

const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(crate) fn terminate_within(
    process: &mut Child,
    timeout: Duration,
) -> Result<ExitStatus, NestedSessionError> {
    kill_process(Pid::from_child(process), Signal::TERM).map_err(InputOutputError::from)?;
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = process.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            return Err(NestedSessionError::TimedOut);
        }
        sleep(POLL_INTERVAL);
    }
}
