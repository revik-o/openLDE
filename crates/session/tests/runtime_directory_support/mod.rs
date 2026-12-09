use std::io::Result as InputOutputResult;

use openlde_end_to_end_testing::runtime_directory;
use tempfile::TempDir;

pub fn temporary_runtime_directory() -> InputOutputResult<TempDir> {
    runtime_directory("openlde-session-test-")
}
