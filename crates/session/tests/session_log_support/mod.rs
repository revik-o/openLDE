use std::fs::{read_dir, read_to_string};
use std::path::Path;

pub fn session_log_text(state_directory: &Path) -> String {
    read_dir(state_directory.join("openlde").join("logs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| read_to_string(entry.path()).ok())
        .collect()
}
