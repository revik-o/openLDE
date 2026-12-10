use std::env::{temp_dir, var_os};
use std::fs::create_dir_all;
use std::io::Result as InputOutputResult;
use std::path::{Path, PathBuf};
use std::process::id;

use tempfile::TempDir;

pub fn runtime_directory(prefix: &str) -> InputOutputResult<TempDir> {
    TempDir::with_prefix_in(
        prefix,
        var_os("XDG_RUNTIME_DIR").map_or_else(temp_dir, PathBuf::from),
    )
}

pub fn process_runtime_directory(parent: &Path, name: &str) -> InputOutputResult<PathBuf> {
    let directory = parent.join(format!("{name}-{}", id()));
    create_dir_all(&directory)?;
    Ok(directory)
}
