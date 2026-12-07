use std::env::{args, var_os};
use std::io::{Write, stdout};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind, take_hook};
use std::path::PathBuf;
use std::process::{ExitCode, id};

use calloop::signals::{Signal, Signals};
use calloop::{EventLoop, LoopSignal};
use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_configuration::{CommandLine, SessionOptions};
use openlde_session::{CrashReport, DisplayEnvironment, LevelFilter, Logging, ResolvedBackend};
use tracing::subscriber::set_global_default;
use tracing::{error, info};

type Launch = (ResolvedBackend, SessionOptions, Signals);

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

fn launch_options(command_line: &CommandLine) -> Option<(ResolvedBackend, SessionOptions)> {
    let informational =
        command_line.version_requested() || args().any(|argument| argument == "--help");
    command_line
        .session_options()
        .ok()
        .filter(|_| !informational)
        .map(|options| {
            let backend =
                ResolvedBackend::choose(options.backend(), &DisplayEnvironment::from_process());
            (backend, options)
        })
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

fn backend_name(backend: ResolvedBackend) -> &'static str {
    match backend {
        ResolvedBackend::Drm => "DRM",
        ResolvedBackend::Nested => "nested",
        ResolvedBackend::Headless => "headless",
    }
}

fn start(backend: ResolvedBackend, compositor: Compositor) -> Result<RunningCompositor, String> {
    let started = match backend {
        ResolvedBackend::Drm => compositor.start_drm(),
        ResolvedBackend::Nested => compositor.start_nested(),
        ResolvedBackend::Headless => compositor.start_headless(),
    };
    started.map_err(failure(backend, "cannot start"))
}

fn failure(
    backend: ResolvedBackend,
    action: &'static str,
) -> impl FnOnce(CompositorError) -> String {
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
    info!("starting the {} backend", backend_name(backend));
    let running = start(backend, compositor)?;
    writeln!(stdout(), "WAYLAND_DISPLAY={socket_name}")
        .map_err(|error| format!("cannot print the socket name: {error}"))?;
    serve(backend, running, termination).map_err(failure(backend, "failure while running"))
}

fn serve(
    backend: ResolvedBackend,
    running: RunningCompositor,
    termination: Signals,
) -> Result<(), CompositorError> {
    match backend {
        ResolvedBackend::Headless => wait_for(termination).and_then(|()| running.stop()),
        ResolvedBackend::Drm | ResolvedBackend::Nested => running.run_until(termination),
    }
}

fn wait_for(termination: Signals) -> Result<(), CompositorError> {
    let mut event_loop: EventLoop<'_, LoopSignal> =
        EventLoop::try_new().map_err(|_| CompositorError::Unavailable)?;
    event_loop
        .handle()
        .insert_source(termination, |_, (), signal| signal.stop())
        .map_err(|_| CompositorError::Unavailable)?;
    let mut signal = event_loop.get_signal();
    event_loop
        .run(None, &mut signal, |_| {})
        .map_err(|_| CompositorError::Unavailable)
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
