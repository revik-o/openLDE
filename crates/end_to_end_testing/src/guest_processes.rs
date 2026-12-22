use std::fs::{read_dir, read_to_string};
use std::io::Result as InputOutputResult;

const PROCESS_DIRECTORY: &str = "/proc";

fn command_name(process_directory: &str) -> Option<String> {
    read_to_string(format!("{process_directory}/comm"))
        .ok()
        .map(|name| name.trim_end().to_owned())
}

fn is_process_directory(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(|name| {
        !name.is_empty() && name.chars().all(|character| character.is_ascii_digit())
    })
}

pub(crate) fn process_is_running(name: &str) -> InputOutputResult<bool> {
    Ok(read_dir(PROCESS_DIRECTORY)?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.path().to_str().map(str::to_owned))
        .filter(|path| is_process_directory(path))
        .filter_map(|path| command_name(&path))
        .any(|command| command == name))
}
