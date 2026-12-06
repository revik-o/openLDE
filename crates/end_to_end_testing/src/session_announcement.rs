use std::io::{BufRead, BufReader};
use std::process::ChildStdout;
use std::sync::mpsc::{Sender, channel};
use std::thread::spawn;
use std::time::Duration;

use crate::nested_session_error::NestedSessionError;

const ANNOUNCEMENT_PREFIX: &str = "WAYLAND_DISPLAY=";

fn socket_name_of(line: &str) -> Option<String> {
    line.strip_prefix(ANNOUNCEMENT_PREFIX).map(str::to_owned)
}

fn forward_first_announcement(output: ChildStdout, sender: &Sender<String>) {
    let mut lines = BufReader::new(output).lines().map_while(Result::ok);
    if let Some(socket_name) = lines.find_map(|line| socket_name_of(&line)) {
        let _ = sender.send(socket_name);
    }
    lines.for_each(drop);
}

pub(crate) fn await_socket_name(
    output: ChildStdout,
    timeout: Duration,
) -> Result<String, NestedSessionError> {
    let (sender, receiver) = channel();
    spawn(move || forward_first_announcement(output, &sender));
    receiver
        .recv_timeout(timeout)
        .map_err(|_| NestedSessionError::NoAnnouncement)
}
