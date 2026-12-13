mod test_sources;

use std::env::var_os;
use std::fs::read_to_string;
use std::io::Result as InputOutputResult;
use std::path::{Path, PathBuf};

use openlde_end_to_end_testing::TestBinaryRun;
use test_sources::files_of_every_tests_directory;

const ANNOUNCED_PATH_TEST: &str = "the_child_announcement_arrives_with_output_captured";
const ANNOUNCED_PATH_MARKER: &str = "OPENLDE_TEST_ANNOUNCED_PATH";
const ANNOUNCEMENT: &str = "announced-path=";
const CURRENT_EXECUTABLE_CALL: &str = concat!("current_exe", "()");

fn runs_current_executable(file: &Path) -> InputOutputResult<bool> {
    Ok(read_to_string(file)?.contains(CURRENT_EXECUTABLE_CALL))
}

#[test]
fn the_child_announcement_arrives_with_output_captured() {
    if let Some(expected) = var_os(ANNOUNCED_PATH_MARKER) {
        println!("{ANNOUNCEMENT}{}", Path::new(&expected).display());
        return;
    }
    let expected = PathBuf::from("announced/directory/path");

    let announced = TestBinaryRun::builder()
        .test_name(ANNOUNCED_PATH_TEST)
        .marker_variable(ANNOUNCED_PATH_MARKER)
        .marker_value(expected.as_path())
        .include_ignored(true)
        .build()
        .announced_path(ANNOUNCEMENT)
        .unwrap();

    assert_eq!(
        announced.as_deref(),
        Some(expected.as_path()),
        "a child that announces its path with println! must still be read because the helper \
         always passes --nocapture, got {announced:?}"
    );
}

#[test]
fn no_test_file_runs_the_test_binary_again_by_itself() {
    let files = files_of_every_tests_directory().unwrap();
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("end_to_end_testing/tests/runtime_directory.rs"))
            && files
                .iter()
                .any(|file| file.ends_with("compositor/tests/shortcuts.rs")),
        "the scan must reach the test directories of the workspace crates"
    );

    let mut offenders: Vec<_> = files
        .iter()
        .filter(|file| runs_current_executable(file).unwrap())
        .collect();
    offenders.sort();

    assert!(
        offenders.is_empty(),
        "no test file may call {CURRENT_EXECUTABLE_CALL} directly; use TestBinaryRun instead, \
         found {offenders:#?}"
    );
}
