use std::fs::{read_dir, read_to_string};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::waiting::wait_for;

const STOP: &str = "-STOP";
const CONTINUE: &str = "-CONT";
const STOP_WAIT: Duration = Duration::from_secs(10);

pub struct SuspendedProcess {
    identifier: u32,
}

impl SuspendedProcess {
    pub fn suspend(identifier: u32) -> Result<Self, String> {
        signal(STOP, identifier)?;
        let suspended = Self { identifier };
        wait_for(
            ("every thread of the nested process must stop", STOP_WAIT),
            || every_thread_is_stopped(identifier),
            |stopped| *stopped,
        )?;
        Ok(suspended)
    }
}

impl Drop for SuspendedProcess {
    fn drop(&mut self) {
        if let Err(message) = signal(CONTINUE, self.identifier) {
            eprintln!("{message}");
        }
    }
}

fn signal(name: &str, identifier: u32) -> Result<(), String> {
    let status = Command::new("kill")
        .args([name, &identifier.to_string()])
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| format!("{error:?}"))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("kill {name} {identifier} ended with {status}"))
}

fn every_thread_is_stopped(identifier: u32) -> Result<bool, String> {
    let threads =
        read_dir(format!("/proc/{identifier}/task")).map_err(|error| format!("{error:?}"))?;
    Ok(threads
        .filter_map(Result::ok)
        .all(|thread| is_stopped(&thread.path().join("stat"))))
}

fn is_stopped(status_path: &Path) -> bool {
    read_to_string(status_path).is_ok_and(|status| {
        status
            .rsplit_once(") ")
            .is_some_and(|(_, fields)| fields.starts_with('T'))
    })
}
