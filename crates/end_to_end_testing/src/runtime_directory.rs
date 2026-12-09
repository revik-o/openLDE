use std::env::{temp_dir, var_os};
use std::io::Result as InputOutputResult;
use std::path::PathBuf;

use tempfile::TempDir;

pub fn runtime_directory(prefix: &str) -> InputOutputResult<TempDir> {
    TempDir::with_prefix_in(
        prefix,
        var_os("XDG_RUNTIME_DIR").map_or_else(temp_dir, PathBuf::from),
    )
}
