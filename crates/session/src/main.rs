use std::env::{args, var_os};
use std::io::{Write, stdout};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind, take_hook};
use std::path::PathBuf;
use std::process::{ExitCode, id};

use calloop::signals::{Signal, Signals};
use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_configuration::{BackendChoice, CommandLine, SessionOptions};
use openlde_session::{CrashReport, LevelFilter, Logging};
use tracing::error;
use tracing::subscriber::set_global_default;

type Launch = (BackendChoice, SessionOptions, Signals);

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

fn graphical_backend(options: &SessionOptions) -> Option<BackendChoice> {
    let display_set = var_os("WAYLAND_DISPLAY").is_some() || var_os("DISPLAY").is_some();
    match options.backend() {
        BackendChoice::Nested => Some(BackendChoice::Nested),
        BackendChoice::Drm => Some(BackendChoice::Drm),
        BackendChoice::Automatic if !display_set => Some(BackendChoice::Drm),
        BackendChoice::Automatic | BackendChoice::Headless => None,
    }
}

fn launch_options(command_line: &CommandLine) -> Option<(BackendChoice, SessionOptions)> {
    let informational =
        command_line.version_requested() || args().any(|argument| argument == "--help");
    command_line
        .session_options()
        .ok()
        .filter(|_| !informational)
        .and_then(|options| graphical_backend(&options).map(|backend| (backend, options)))
}

fn launch(command_line: &CommandLine) -> Result<Option<Launch>, String> {
    launch_options(command_line)
        .map(|(backend, options)| {
            Signals::new(&[Signal::SIGTERM])
                .map(|termination| (backend, options, termination))
                .map_err(|error| format!("cannot wait for SIGTERM: {error}"))
        })
        .transpose()
}

fn backend_name(backend: BackendChoice) -> &'static str {
    match backend {
        BackendChoice::Drm => "DRM",
        BackendChoice::Automatic | BackendChoice::Nested | BackendChoice::Headless => "nested",
    }
}

fn start(backend: BackendChoice, compositor: Compositor) -> Result<RunningCompositor, String> {
    let started = match backend {
        BackendChoice::Drm => compositor.start_drm(),
        BackendChoice::Automatic | BackendChoice::Nested | BackendChoice::Headless => {
            compositor.start_nested()
        }
    };
    started.map_err(failure(backend, "cannot start"))
}

fn failure(backend: BackendChoice, action: &'static str) -> impl FnOnce(CompositorError) -> String {
    move |error| {
        format!(
            "{action} the {} compositor: {error:?}",
            backend_name(backend)
        )
    }
}

fn run_compositor((backend, options, termination): Launch) -> Result<(), String> {
    let runtime_directory = var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is not set")?;
    let socket_name = options
        .socket_name()
        .map_or_else(|| format!("openlde-{}", id()), str::to_owned);
    let compositor = Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name(socket_name.as_str())
        .build();
    let running = start(backend, compositor)?;
    writeln!(stdout(), "WAYLAND_DISPLAY={socket_name}")
        .map_err(|error| format!("cannot print the socket name: {error}"))?;
    running
        .run_until(termination)
        .map_err(failure(backend, "failure while running"))
}

fn report_failure(message: &str) -> ExitCode {
    error!("{message}");
    ExitCode::FAILURE
}

fn run(logging: &Logging, launched: Result<Option<Launch>, String>) -> ExitCode {
    match logging.subscriber() {
        Ok(subscriber) => {
            if let Err(error) = set_global_default(subscriber) {
                eprintln!("failed to install session logging: {error}");
            }
        }
        Err(error) => eprintln!("{error}"),
    }
    match launched.and_then(|launch| launch.map(run_compositor).transpose()) {
        Ok(Some(())) => ExitCode::SUCCESS,
        Ok(None) => CommandLine::from_environment().answer_informational_request("openlde"),
        Err(message) => report_failure(&message),
    }
}

fn main() -> ExitCode {
    let launched = launch(&CommandLine::from_environment());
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
    let outcome = catch_unwind(AssertUnwindSafe(|| run(&logging, launched)));
    drop(take_hook());
    outcome.unwrap_or_else(|payload| resume_unwind(payload))
}
