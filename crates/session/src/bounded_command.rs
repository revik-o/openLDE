use std::process::{Child, Command, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub(crate) const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(crate) fn run_bounded(command: &mut Command, limit: Duration) -> Result<ExitStatus, String> {
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot run: {error}"))?;
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if let Some(status) = exit_status(&mut child)? {
            return Ok(status);
        }
        sleep(POLL_INTERVAL);
    }
    exit_status(&mut child)?.map_or_else(|| abandon(&mut child), Ok)
}

fn exit_status(child: &mut Child) -> Result<Option<ExitStatus>, String> {
    child
        .try_wait()
        .map_err(|error| format!("cannot wait for the command: {error}"))
}

fn abandon(child: &mut Child) -> Result<ExitStatus, String> {
    child
        .kill()
        .and_then(|()| child.wait())
        .map_err(|error| format!("cannot stop the command: {error}"))
        .and_then(|_| Err("the command did not finish in time".to_owned()))
}
