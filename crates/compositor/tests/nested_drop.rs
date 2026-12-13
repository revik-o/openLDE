mod host_environment;

use std::env::var_os;
use std::error::Error;
use std::io::{copy, stdout};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{ExitStatus, exit};
use std::thread::{sleep, spawn};
use std::time::Duration;

use openlde_compositor::{Compositor, CompositorError};
use openlde_end_to_end_testing::{TestBinaryRun, runtime_directory};

use host_environment::{host_environment, removed_host_variables};

const HOSTED_RUNTIME_DIRECTORY: &str = "OPENLDE_NESTED_DROP_RUNTIME_DIRECTORY";
const HOST_SOCKET: &str = "host";
const NESTED_SOCKET: &str = "nested";
const HOSTED_TIMEOUT: Duration = Duration::from_secs(30);

fn main() -> Result<(), Box<dyn Error>> {
    if let Some(runtime_directory) = var_os(HOSTED_RUNTIME_DIRECTORY) {
        return dropped_nested_handle_releases_the_socket(Path::new(&runtime_directory));
    }
    let directory = runtime_directory("openlde-nested-drop-")?;
    let status = run_under_headless_host(directory.path())?;
    assert!(
        status.success(),
        "dropped_nested_handle_releases_the_socket failed with {status}"
    );
    Ok(())
}

fn compositor(runtime_directory: &Path, socket_name: &str) -> Compositor {
    Compositor::builder()
        .runtime_directory(runtime_directory.to_path_buf())
        .socket_name(socket_name)
        .build()
}

fn described<Value>(result: Result<Value, CompositorError>) -> Result<Value, String> {
    result.map_err(|error| format!("compositor error: {error:?}"))
}

fn run_under_headless_host(runtime_directory: &Path) -> Result<ExitStatus, Box<dyn Error>> {
    let host = described(compositor(runtime_directory, HOST_SOCKET).start_headless())?;
    let hosted = TestBinaryRun::builder()
        .marker_variable(HOSTED_RUNTIME_DIRECTORY)
        .marker_value(runtime_directory)
        .environment(host_environment(runtime_directory, host.socket_path()))
        .removed_environment(removed_host_variables())
        .build();
    let status = hosted.start().and_then(|mut process| {
        if let Some(mut output) = process.child().stdout.take() {
            copy(&mut output, &mut stdout())?;
        }
        process.child().wait()
    });
    described(host.stop())?;
    Ok(status?)
}

fn dropped_nested_handle_releases_the_socket(
    runtime_directory: &Path,
) -> Result<(), Box<dyn Error>> {
    spawn(|| {
        sleep(HOSTED_TIMEOUT);
        exit(1);
    });
    let nested = described(compositor(runtime_directory, NESTED_SOCKET).start_nested())?;
    let socket_path = nested.socket_path().to_path_buf();
    assert!(
        UnixStream::connect(&socket_path).is_ok(),
        "the nested socket must accept a connection while the handle is alive"
    );

    drop(nested);

    assert!(
        UnixStream::connect(&socket_path).is_err(),
        "dropping the handle before run_until must close the nested socket"
    );
    assert!(
        !socket_path.exists(),
        "dropping the handle before run_until must remove the socket file"
    );
    Ok(())
}
