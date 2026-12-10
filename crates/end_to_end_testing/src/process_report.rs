use std::fs::{read_dir, read_to_string};
use std::io::Result as InputOutputResult;
use std::path::Path;

const STATUS_LABELS: [&str; 4] = ["State", "SigPnd", "ShdPnd", "SigBlk"];

pub(crate) fn describe_process(process: u32) -> String {
    let threads = describe_threads(process)
        .unwrap_or_else(|error| format!("its threads cannot be listed: {error}"));
    format!("process {process} did not exit before the deadline\n{threads}")
}

fn describe_threads(process: u32) -> InputOutputResult<String> {
    read_dir(format!("/proc/{process}/task"))?
        .map(|entry| entry.map(|task| describe_thread(&task.path())))
        .collect::<InputOutputResult<Vec<_>>>()
        .map(|lines| lines.join("\n"))
}

fn describe_thread(task: &Path) -> String {
    let status = read_field(task, "status");
    let status_fields = STATUS_LABELS
        .map(|label| format!("{label}: {}", status_field(&status, label)))
        .join(", ");
    format!(
        "{} comm: {}, wchan: {}, {status_fields}",
        task.display(),
        read_field(task, "comm"),
        read_field(task, "wchan"),
    )
}

fn read_field(task: &Path, file: &str) -> String {
    read_to_string(task.join(file)).map_or_else(
        |error| format!("unreadable ({error})"),
        |text| text.trim().to_owned(),
    )
}

fn status_field<'status>(status: &'status str, label: &str) -> &'status str {
    status
        .lines()
        .find_map(|line| line.strip_prefix(label)?.strip_prefix(':'))
        .map_or("unknown", str::trim)
}
