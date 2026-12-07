use std::env::{temp_dir, var_os};
use std::io::Result as InputOutputResult;
use std::path::PathBuf;

use tempfile::TempDir;

pub fn temporary_runtime_directory() -> InputOutputResult<TempDir> {
    TempDir::with_prefix_in(
        "openlde-session-test-",
        var_os("XDG_RUNTIME_DIR").map_or_else(temp_dir, PathBuf::from),
    )
}
