use std::env::{current_exe, temp_dir, var_os};
use std::error::Error;
use std::fs::{create_dir_all, remove_dir_all};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, ExitStatus, exit, id};
use std::thread::{sleep, spawn};
use std::time::Duration;

use openlde_compositor::{Compositor, CompositorError};

const HOSTED_RUNTIME_DIRECTORY: &str = "OPENLDE_NESTED_DROP_RUNTIME_DIRECTORY";
const HOST_SOCKET: &str = "host";
const NESTED_SOCKET: &str = "nested";
const HOSTED_TIMEOUT: Duration = Duration::from_secs(30);

fn main() -> Result<(), Box<dyn Error>> {
    if let Some(runtime_directory) = var_os(HOSTED_RUNTIME_DIRECTORY) {
        return dropped_nested_handle_releases_the_socket(Path::new(&runtime_directory));
    }
    let runtime_directory = temp_dir().join(format!("openlde-nested-drop-{}", id()));
    create_dir_all(&runtime_directory)?;
    let status = run_under_headless_host(&runtime_directory);
    remove_dir_all(&runtime_directory)?;
    let status = status?;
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
    let status = Command::new(current_exe()?)
        .env(HOSTED_RUNTIME_DIRECTORY, runtime_directory)
        .env("XDG_RUNTIME_DIR", runtime_directory)
        .env("WAYLAND_DISPLAY", host.socket_path())
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("MESA_SHADER_CACHE_DISABLE", "true")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DISPLAY")
        .status();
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
