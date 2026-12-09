use std::iter::repeat_with;
use std::process::{Child, Command, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

const POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(crate) fn run_bounded(mut command: Command, limit: Duration) -> Result<ExitStatus, String> {
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot run: {error}"))?;
    let deadline = Instant::now() + limit;
    repeat_with(|| poll(&mut child, deadline))
        .find_map(|state| state)
        .unwrap_or_else(|| Err("no result".to_owned()))
}

fn poll(child: &mut Child, deadline: Instant) -> Option<Result<ExitStatus, String>> {
    match child.try_wait() {
        Ok(Some(status)) => Some(Ok(status)),
        Ok(None) if Instant::now() < deadline => {
            sleep(POLL_INTERVAL);
            None
        }
        Ok(None) => Some(abandon(child)),
        Err(error) => Some(Err(format!("cannot wait for the command: {error}"))),
    }
}

fn abandon(child: &mut Child) -> Result<ExitStatus, String> {
    child
        .kill()
        .and_then(|()| child.wait())
        .map_err(|error| format!("cannot stop the command: {error}"))
        .and_then(|_| Err("the command did not finish in time".to_owned()))
}
