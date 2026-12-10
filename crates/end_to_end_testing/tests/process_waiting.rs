use std::process::{Child, Command, Stdio};
use std::time::Duration;

use openlde_end_to_end_testing::wait_for_exit;
use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};

const SHORT_DEADLINE: Duration = Duration::from_millis(100);

struct ReapedChild(Child);

impl Drop for ReapedChild {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

#[test]
fn exit_is_seen_after_a_stalled_deadline() {
    let mut child = ReapedChild(Command::new("true").stderr(Stdio::null()).spawn().unwrap());
    waitid(
        WaitId::Pid(Pid::from_child(&child.0)),
        WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
    )
    .unwrap();

    let status = wait_for_exit(&mut child.0, Duration::ZERO).unwrap();

    assert_eq!(
        status.and_then(|status| status.code()),
        Some(0),
        "a child that exited before the deadline must be reported as exited when the caller first looks after the deadline, got {status:?}"
    );
}

#[test]
fn running_child_is_reported_as_a_miss() {
    let mut child = ReapedChild(
        Command::new("sleep")
            .arg("30")
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );

    let status = wait_for_exit(&mut child.0, SHORT_DEADLINE).unwrap();

    assert!(
        status.is_none(),
        "a child still running after the deadline must be reported as a miss, got {status:?}"
    );
}
