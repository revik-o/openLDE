use std::io::{Error as InputOutputError, ErrorKind, Result as InputOutputResult};
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

const POLL_INTERVAL: Duration = Duration::from_millis(50);

pub(crate) fn wait_for_path(
    path: &Path,
    deadline: Duration,
    description: &str,
) -> InputOutputResult<()> {
    let end = Instant::now() + deadline;
    while !path.exists() {
        if Instant::now() >= end {
            return Err(InputOutputError::new(
                ErrorKind::TimedOut,
                format!("{description} did not appear at {}", path.display()),
            ));
        }
        sleep(POLL_INTERVAL);
    }
    Ok(())
}
