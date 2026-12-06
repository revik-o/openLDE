use std::fmt::Debug;
use std::process::exit;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

pub fn exit_after(timeout: Duration) {
    spawn(move || {
        sleep(timeout);
        exit(1);
    });
}

const POLL_INTERVAL: Duration = Duration::from_millis(100);

pub fn wait_for<Value: Debug>(
    (description, timeout): (&str, Duration),
    mut sample: impl FnMut() -> Result<Value, String>,
    accept: impl Fn(&Value) -> bool,
) -> Result<Value, String> {
    let deadline = Instant::now() + timeout;
    loop {
        let value = sample()?;
        if accept(&value) {
            return Ok(value);
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "{description}; still not true after {timeout:?}, last observed {value:?}"
            ));
        }
        sleep(POLL_INTERVAL);
    }
}
