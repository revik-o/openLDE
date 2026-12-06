use std::env::{args, var_os};
use std::io::{Write, stdout};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind, take_hook};
use std::path::PathBuf;
use std::process::{ExitCode, id};

use calloop::signals::{Signal, Signals};
use openlde_compositor::Compositor;
use openlde_configuration::{BackendChoice, CommandLine, SessionOptions};
use openlde_session::{CrashReport, LevelFilter, Logging};
use tracing::error;
use tracing::subscriber::set_global_default;

type NestedLaunch = (SessionOptions, Signals);

fn state_directory() -> PathBuf {
    var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            var_os("HOME").map_or_else(
                || PathBuf::from(".local/state"),
                |home| PathBuf::from(home).join(".local/state"),
            )
        })
}

fn nested_options(command_line: &CommandLine) -> Option<SessionOptions> {
    let informational =
        command_line.version_requested() || args().any(|argument| argument == "--help");
    command_line
        .session_options()
        .ok()
        .filter(|options| options.backend() == BackendChoice::Nested && !informational)
}

fn nested_launch(command_line: &CommandLine) -> Result<Option<NestedLaunch>, String> {
    nested_options(command_line)
        .map(|options| {
            Signals::new(&[Signal::SIGTERM])
                .map(|termination| (options, termination))
                .map_err(|error| format!("cannot wait for SIGTERM: {error}"))
        })
        .transpose()
}

fn run_nested((options, termination): NestedLaunch) -> Result<(), String> {
    let runtime_directory = var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is not set")?;
    let socket_name = options
        .socket_name()
        .map_or_else(|| format!("openlde-{}", id()), str::to_owned);
    let compositor = Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name(socket_name.as_str())
        .build()
        .start_nested()
        .map_err(|error| format!("cannot start the nested compositor: {error:?}"))?;
    writeln!(stdout(), "WAYLAND_DISPLAY={socket_name}")
        .map_err(|error| format!("cannot print the socket name: {error}"))?;
    compositor
        .run_until(termination)
        .map_err(|error| format!("the nested compositor failed: {error:?}"))
}

fn report_failure(message: &str) -> ExitCode {
    error!("{message}");
    ExitCode::FAILURE
}

fn run(logging: &Logging, launch: Result<Option<NestedLaunch>, String>) -> ExitCode {
    match logging.subscriber() {
        Ok(subscriber) => {
            if let Err(error) = set_global_default(subscriber) {
                eprintln!("failed to install session logging: {error}");
            }
        }
        Err(error) => eprintln!("{error}"),
    }
    match launch.and_then(|nested| nested.map(run_nested).transpose()) {
        Ok(Some(())) => ExitCode::SUCCESS,
        Ok(None) => CommandLine::from_environment().answer_informational_request("openlde"),
        Err(message) => report_failure(&message),
    }
}

fn main() -> ExitCode {
    let launch = nested_launch(&CommandLine::from_environment());
    let state_home = state_directory();
    let crash_state_directory = state_home.join("openlde");
    let logging = Logging::builder()
        .state_directory(state_home)
        .level_filter(LevelFilter::from_environment("OPENLDE_LOG"))
        .build();
    CrashReport::builder()
        .state_directory(crash_state_directory)
        .log_file_path(logging.log_file_path().to_path_buf())
        .build()
        .install_panic_hook();
    let outcome = catch_unwind(AssertUnwindSafe(|| run(&logging, launch)));
    drop(take_hook());
    outcome.unwrap_or_else(|payload| resume_unwind(payload))
}
