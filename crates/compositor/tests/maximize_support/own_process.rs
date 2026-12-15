use std::env::var_os;

use openlde_end_to_end_testing::TestBinaryRun;

const OWN_PROCESS: &str = "OPENLDE_TEST_OWN_PROCESS";

pub fn run_in_own_process(test_name: &str, scenario: impl FnOnce()) -> Option<(bool, String)> {
    if var_os(OWN_PROCESS).is_some() {
        scenario();
        return Some((true, String::new()));
    }
    let output = TestBinaryRun::builder()
        .test_name(test_name)
        .marker_variable(OWN_PROCESS)
        .include_ignored(true)
        .environment(vec![("RUST_BACKTRACE".to_owned(), "0".into())])
        .build()
        .run()
        .ok()?;
    let ran = String::from_utf8_lossy(&output.stdout).contains("1 passed");
    let errors = String::from_utf8_lossy(&output.stderr);
    let unindented = errors
        .lines()
        .filter(|line| !line.starts_with(' ') && *line != "stack backtrace:")
        .collect::<Vec<_>>()
        .join("\n");
    Some((
        output.status.success() && ran,
        format!("{}\n{unindented}", output.status),
    ))
}
