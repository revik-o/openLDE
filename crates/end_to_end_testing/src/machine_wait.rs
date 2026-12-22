use std::fs::read_to_string;
use std::io::{Error as InputOutputError, ErrorKind, Result as InputOutputResult};
use std::path::Path;
use std::process::Child;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::guest_report::GuestReport;

const POLL_INTERVAL: Duration = Duration::from_millis(200);

fn read_report(results_path: &Path) -> Option<GuestReport> {
    let text = read_to_string(results_path).ok()?;
    GuestReport::from_toml(&text).ok()
}

pub(crate) fn await_report(
    machine: &mut Child,
    results_path: &Path,
    deadline: Duration,
) -> InputOutputResult<GuestReport> {
    let end = Instant::now() + deadline;
    let outcome = loop {
        if let Some(report) = read_report(results_path) {
            break Ok(report);
        }
        match machine.try_wait() {
            Ok(None) => {}
            Ok(Some(status)) => {
                break Err(InputOutputError::other(format!(
                    "the virtual machine ended with {status} before the guest wrote results"
                )));
            }
            Err(error) => break Err(error),
        }
        if Instant::now() >= end {
            break Err(InputOutputError::new(
                ErrorKind::TimedOut,
                "the guest wrote no results in time",
            ));
        }
        sleep(POLL_INTERVAL);
    };
    let _ = machine.kill();
    let _ = machine.wait();
    outcome
}
