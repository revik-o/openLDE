use std::fs::{DirEntry, read_dir, read_to_string};
use std::io::{Error as InputOutputError, Result as InputOutputResult};

const PROCESS_DIRECTORY: &str = "/proc";
const COMMAND_NAME_BYTES: usize = 15;

fn command_name(entry: &DirEntry) -> Option<String> {
    read_to_string(entry.path().join("comm"))
        .ok()
        .map(|name| name.trim_end().to_owned())
}

fn is_process_directory(entry: &DirEntry) -> bool {
    entry.file_name().to_str().is_some_and(|name| {
        !name.is_empty() && name.chars().all(|character| character.is_ascii_digit())
    })
}

pub(crate) fn process_is_running(name: &str) -> InputOutputResult<bool> {
    if name.len() > COMMAND_NAME_BYTES {
        return Err(InputOutputError::other(format!(
            "name longer than {COMMAND_NAME_BYTES} bytes cannot match /proc/<pid>/comm"
        )));
    }
    Ok(read_dir(PROCESS_DIRECTORY)?
        .filter_map(Result::ok)
        .filter(is_process_directory)
        .filter_map(|entry| command_name(&entry))
        .any(|command| command == name))
}
