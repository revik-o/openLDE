mod fake_compositor;

use std::env::{current_exe, var_os};
use std::io::{ErrorKind, Result as InputOutputResult, Write, stdout};
use std::path::{Path, PathBuf};
use std::process::Command;

use openlde_end_to_end_testing::{
    Colour, TestClient, TestClientError, WindowRequest, process_runtime_directory,
    runtime_directory,
};
use wayland_client::DispatchError;
use wayland_client::backend::WaylandError;

use crate::fake_compositor::FakeCompositor;

const PARENT_VARIABLE: &str = "OPENLDE_TEST_RUNTIME_PARENT";
const ANNOUNCEMENT: &str = "runtime-directory=";
const TWO_PROCESSES_TEST: &str =
    "two_processes_of_one_test_binary_get_different_runtime_directories";

fn announce_runtime_directory(parent: &Path) -> InputOutputResult<()> {
    let directory = process_runtime_directory(parent, "shared-name")?;
    writeln!(stdout(), "{ANNOUNCEMENT}{}", directory.display())
}

fn runtime_directory_of_another_process(parent: &Path) -> InputOutputResult<Option<PathBuf>> {
    let output = Command::new(current_exe()?)
        .args([
            TWO_PROCESSES_TEST,
            "--exact",
            "--include-ignored",
            "--nocapture",
        ])
        .env(PARENT_VARIABLE, parent)
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.split_once(ANNOUNCEMENT))
        .map(|(_, directory)| PathBuf::from(directory)))
}

fn window_request(title: &str) -> WindowRequest {
    WindowRequest::builder()
        .title(title)
        .application_identifier("openlde.gone_compositor")
        .width(16)
        .height(16)
        .colour(Colour::opaque(1, 2, 3))
        .build()
}

fn input_output_kind(error: &TestClientError) -> Option<ErrorKind> {
    match error {
        TestClientError::InputOutput(error)
        | TestClientError::Dispatch(DispatchError::Backend(WaylandError::Io(error))) => {
            Some(error.kind())
        }
        _ => None,
    }
}

#[test]
fn two_processes_of_one_test_binary_get_different_runtime_directories() {
    if let Some(parent) = var_os(PARENT_VARIABLE) {
        announce_runtime_directory(Path::new(&parent)).unwrap();
        return;
    }
    let parent = runtime_directory("t1115-").unwrap();

    let first = runtime_directory_of_another_process(parent.path()).unwrap();
    let second = runtime_directory_of_another_process(parent.path()).unwrap();

    assert!(
        first.is_some() && second.is_some(),
        "both processes must announce a runtime directory, got {first:?} and {second:?}"
    );
    assert!(
        first.as_deref().is_some_and(Path::is_dir),
        "the first process must create and announce its runtime directory, got {first:?}"
    );
    assert_ne!(
        first, second,
        "two processes of one test binary must not share a runtime directory"
    );
}

#[test]
fn a_window_that_cannot_map_reports_the_real_error() {
    let compositor = FakeCompositor::start("t1115-gone").unwrap();
    let mut client = TestClient::connect(compositor.socket_path()).unwrap();
    let _mapped = client.open_window(&window_request("Mapped")).unwrap();
    drop(compositor);

    let error = client.open_window(&window_request("Unmappable")).err();

    let kind = error.as_ref().and_then(input_output_kind);
    assert!(
        matches!(
            kind,
            Some(
                ErrorKind::BrokenPipe
                    | ErrorKind::ConnectionReset
                    | ErrorKind::ConnectionAborted
                    | ErrorKind::UnexpectedEof
            )
        ),
        "a window whose compositor is gone must report a connection error, got {error:?}"
    );
}
