use std::env::current_exe;
use std::fs::read_to_string;
use std::io::{
    BufRead, BufReader, Error as InputOutputError, ErrorKind, Result as InputOutputResult, Write,
    stdout,
};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::str::FromStr;
use std::sync::mpsc::channel;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_end_to_end_testing::{
    CapturedProcess, EXIT_DEADLINE, NestedSession, NestedSessionError, wait_for_exit,
};
use rustix::process::{Pid, Signal, kill_process, kill_process_group, test_kill_process_group};
use tempfile::TempDir;

pub const DRIVER_VARIABLE: &str = "OPENLDE_TEST_CAPTURE_DRIVER";
pub const DELIBERATE_FAILURE: &str = "the-driver-fails-on-purpose";
pub const SLOW_DRAIN_MODE: &str = "slow-drain";
pub const OUTSIDER_MODE: &str = "outsider";
pub const CLOSED_BEFORE_DRAIN_LINE: &str = "closed-before-drain";
pub const BEYOND_THE_TAIL: &str = "line-from-more-than-64-kibibytes-back";
pub const WITHIN_THE_TAIL: &str = "line-from-60-kibibytes-back";
pub const LAST_LINE: &str = "line-written-just-before-the-exit";
pub const TEN_MEBIBYTES_TO_STANDARD_ERROR: &str = "exec head -c 10485760 /dev/zero >&2";
pub const SESSION_THAT_NAMES_ITS_STANDARD_ERROR: &str = r#"#!/bin/sh
trap 'exit 0' TERM
echo "WAYLAND_DISPLAY=$(readlink /proc/$$/fd/2)"
while :; do sleep 0.05; done
"#;
pub const REASON_FOR_SILENCE: &str = "the-session-says-why-it-cannot-start";
pub const SESSION_THAT_NEVER_ANNOUNCES: &str = "#!/bin/sh
echo the-session-says-why-it-cannot-start >&2
exit 1
";
const LONG_COMPLAINT: &str = r#"
printf '%s\n' "$0" >&2
head -c 102400 /dev/zero | tr '\0' x >&2
printf '\n%s\n' "$1" >&2
head -c 61440 /dev/zero | tr '\0' x >&2
printf '\n%s\n' "$2" >&2
"#;
const WRITE_EXECUTABLE: &str = r#"printf '%s' "$1" > "$0" && chmod 700 "$0""#;
const LEAVE_A_GRANDCHILD: &str = r#"sleep 30 >/dev/null & echo "grandchild=$!" >&2"#;
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const LONG_SLEEP_LIFETIME: Duration = Duration::from_secs(30);
const SLOW_DRAIN_DELAY: Duration = Duration::from_millis(800);
const LONG_SLEEP_WITH_GRANDCHILD: &str = r#"sleep 30 >/dev/null 2>&1 &
grandchild=$!
echo "captured=$$ grandchild=$grandchild"
exec sleep 30"#;
const WRITE_AND_EXIT: &str = r#"printf '%s\n' "$0" >&2"#;
const LEAVE_AN_OUTSIDER: &str =
    r#"setsid sh -c 'echo "outsider=$$"; exec sleep 30 >/dev/null' </dev/null &"#;

#[derive(Builder, Copy, Clone, Debug)]
pub struct CapturedGroup {
    captured: i32,
    grandchild: i32,
    group: i32,
}

impl CapturedGroup {
    pub fn still_alive_after(self, bound: Duration) -> (bool, bool, bool) {
        let end = Instant::now() + bound;
        while self.any_alive() && Instant::now() < end {
            sleep(POLL_INTERVAL);
        }
        (
            runs(self.captured),
            runs(self.grandchild),
            group_is_alive(self.group),
        )
    }

    pub fn kill_remaining(self) {
        if let Some(group) = Pid::from_raw(self.group) {
            let _ = kill_process_group(group, Signal::KILL);
        }
        kill_if_running(self.captured);
        kill_if_running(self.grandchild);
    }

    fn any_alive(self) -> bool {
        runs(self.captured) || runs(self.grandchild) || group_is_alive(self.group)
    }
}

pub fn run_failing_driver(test_name: &str) -> InputOutputResult<(bool, String)> {
    run_failing_driver_with_mode(test_name, "1")
}

pub fn run_failing_driver_with_mode(
    test_name: &str,
    mode: &str,
) -> InputOutputResult<(bool, String)> {
    let output = Command::new(current_exe()?)
        .args([test_name, "--exact", "--include-ignored"])
        .env(DRIVER_VARIABLE, mode)
        .output()?;
    let printed = [&output.stdout, &output.stderr]
        .map(|stream| String::from_utf8_lossy(stream))
        .concat();
    Ok((!output.status.success(), printed))
}

pub fn start_stand_in(
    directory: &TempDir,
    script: &str,
) -> Result<NestedSession, NestedSessionError> {
    let binary = directory.path().join("stand-in-session");
    let written = Command::new("sh")
        .args(["-c", WRITE_EXECUTABLE])
        .arg(&binary)
        .arg(script)
        .stderr(Stdio::null())
        .status()?;
    assert!(written.success(), "the stand-in session must be written");
    NestedSession::builder()
        .binary(binary)
        .host_socket(directory.path().join("host"))
        .runtime_directory(directory.path())
        .build()
        .start()
}

pub fn complain_at_length() -> InputOutputResult<(CapturedProcess, Option<ExitStatus>)> {
    let mut process = CapturedProcess::start(Command::new("sh").args([
        "-c",
        LONG_COMPLAINT,
        BEYOND_THE_TAIL,
        WITHIN_THE_TAIL,
        LAST_LINE,
    ]))?;
    let status = wait_for_exit(process.child(), EXIT_DEADLINE)?;
    Ok((process, status))
}

pub fn spawn_interruptible_driver(test_name: &str) -> InputOutputResult<Child> {
    Command::new(current_exe()?)
        .args([test_name, "--exact", "--include-ignored", "--nocapture"])
        .env(DRIVER_VARIABLE, "1")
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
}

pub fn read_announced_line(
    output: ChildStdout,
    marker: &'static str,
    bound: Duration,
) -> Option<String> {
    let (sender, receiver) = channel();
    spawn(move || {
        let mut lines = BufReader::new(output).lines().map_while(Result::ok);
        if let Some(found) = lines.find(|line| line.contains(marker)) {
            let _ = sender.send(found);
        }
    });
    receiver.recv_timeout(bound).ok()
}

pub fn number_after<Number: FromStr>(printed: &str, label: &str) -> Option<Number> {
    let (_, rest) = printed.split_once(label)?;
    rest.split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

pub fn process_group_of(process_identifier: i32) -> Option<i32> {
    let stat = read_to_string(format!("/proc/{process_identifier}/stat")).ok()?;
    let (_, fields) = stat.rsplit_once(')')?;
    fields.split_whitespace().nth(2)?.parse().ok()
}

pub fn runs(process_identifier: i32) -> bool {
    read_to_string(format!("/proc/{process_identifier}/stat"))
        .is_ok_and(|stat| !stat.contains(") Z "))
}

pub fn still_runs_after(process_identifier: i32, bound: Duration) -> bool {
    let end = Instant::now() + bound;
    while runs(process_identifier) && Instant::now() < end {
        sleep(POLL_INTERVAL);
    }
    runs(process_identifier)
}

pub fn kill_if_running(process_identifier: i32) {
    if let Some(identifier) = Pid::from_raw(process_identifier).filter(|_| runs(process_identifier))
    {
        let _ = kill_process(identifier, Signal::KILL);
    }
}

fn group_is_alive(group: i32) -> bool {
    Pid::from_raw(group).is_some_and(|group| test_kill_process_group(group).is_ok())
}

fn finish_and_drop(mut process: CapturedProcess) -> InputOutputResult<Duration> {
    let status = wait_for_exit(process.child(), EXIT_DEADLINE)?;
    println!("process={}", process.child().id());
    println!("code={:?}", status.and_then(|status| status.code()));
    let dropping = Instant::now();
    drop(process);
    Ok(dropping.elapsed())
}

pub fn drop_after_leaving_a_grandchild() -> InputOutputResult<()> {
    let process = CapturedProcess::start(Command::new("sh").args(["-c", LEAVE_A_GRANDCHILD]))?;
    let elapsed = finish_and_drop(process)?;
    println!("drop-milliseconds={}", elapsed.as_millis());
    Ok(())
}

fn start_and_read_announcement(
    script: &str,
    marker: &'static str,
) -> InputOutputResult<(CapturedProcess, String)> {
    let mut process = CapturedProcess::start(
        Command::new("sh")
            .args(["-c", script])
            .stdout(Stdio::piped()),
    )?;
    let output = process
        .child()
        .stdout
        .take()
        .ok_or_else(|| InputOutputError::new(ErrorKind::BrokenPipe, "missing child stdout"))?;
    let line = read_announced_line(output, marker, EXIT_DEADLINE)
        .ok_or_else(|| InputOutputError::new(ErrorKind::TimedOut, "no child announcement"))?;
    Ok((process, line))
}

pub fn run_captured_long_sleep() -> InputOutputResult<()> {
    let (process, line) = start_and_read_announcement(LONG_SLEEP_WITH_GRANDCHILD, "captured=")?;
    writeln!(stdout(), "{line}")?;
    stdout().flush()?;
    sleep(LONG_SLEEP_LIFETIME);
    drop(process);
    Ok(())
}

pub fn drop_with_slow_drain() -> InputOutputResult<()> {
    let process = CapturedProcess::start_with_drain_delay(
        Command::new("sh").args(["-c", WRITE_AND_EXIT, CLOSED_BEFORE_DRAIN_LINE]),
        SLOW_DRAIN_DELAY,
    )?;
    finish_and_drop(process)?;
    Ok(())
}

pub fn drop_after_leaving_an_outsider() -> InputOutputResult<()> {
    let (process, line) = start_and_read_announcement(LEAVE_AN_OUTSIDER, "outsider=")?;
    println!("{line}");
    finish_and_drop(process)?;
    Ok(())
}

pub fn run_slow_drain_driver(mode: &str) -> InputOutputResult<bool> {
    match mode {
        SLOW_DRAIN_MODE => drop_with_slow_drain().map(|()| true),
        OUTSIDER_MODE => drop_after_leaving_an_outsider().map(|()| true),
        _ => Ok(false),
    }
}
