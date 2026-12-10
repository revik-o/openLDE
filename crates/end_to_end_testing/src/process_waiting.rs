use std::io::Result as InputOutputResult;
use std::process::{Child, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::process_report::describe_process;

const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub fn wait_for_exit(
    child: &mut Child,
    deadline: Duration,
) -> InputOutputResult<Option<ExitStatus>> {
    let end = Instant::now() + deadline;
    while Instant::now() < end {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        sleep(POLL_INTERVAL);
    }
    let status = child.try_wait()?;
    if status.is_none() {
        eprintln!("{}", describe_process(child.id()));
    }
    Ok(status)
}
