mod background_colour;
mod terminal_launcher;

use std::env::{args, var_os};
use std::io::{Write, stdout};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind, take_hook};
use std::path::PathBuf;
use std::process::{ExitCode, id};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use calloop::signals::{Signal, Signals};
use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_configuration::{CommandLine, SessionOptions};
use openlde_session::{
    CrashReport, DisplayEnvironment, LevelFilter, LogBridge, Logging, PerformanceProbe,
    ResolvedBackend, SessionEnvironment,
};
use tracing::subscriber::set_global_default;
use tracing::{error, info};

use crate::background_colour::background_colour;
use crate::terminal_launcher::terminal_launcher;

type Launch = (ResolvedBackend, SessionOptions, Signals);
type SharedProbe = Arc<Mutex<PerformanceProbe>>;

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

fn frame_observer(probe: &SharedProbe) -> Box<dyn Fn(Instant) + Send> {
    let probe = Arc::clone(probe);
    Box::new(move |now| {
        if let Ok(mut shared) = probe.try_lock() {
            shared.frame_presented(now);
        }
    })
}

fn report_probe(probe: &SharedProbe) {
    if let Ok(shared) = probe.lock() {
        shared.report();
    }
}

fn run_compositor((backend, options, termination): Launch) -> Result<(), String> {
    let probe = Arc::new(Mutex::new(PerformanceProbe::started_now()));
    let runtime_directory = var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or("XDG_RUNTIME_DIR is not set")?;
    let socket_name = options
        .socket_name()
        .map_or_else(|| format!("openlde-{}", id()), str::to_owned);
    let environment = SessionEnvironment::builder()
        .wayland_display(socket_name.as_str())
        .backend(backend)
        .build();
    let compositor = Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name(socket_name.as_str())
        .background_colour(background_colour())
        .maybe_open_terminal(terminal_launcher(environment.clone()))
        .frame_observer(frame_observer(&probe))
        .build();
    info!("starting the {} backend", backend_name(backend));
    let running = start(backend, compositor)?;
    writeln!(stdout(), "WAYLAND_DISPLAY={socket_name}")
        .map_err(|error| format!("cannot print the socket name: {error}"))?;
    let _published = environment.publish();
    let outcome = running
        .run_until(termination)
        .map_err(failure(backend, "failure while running"));
    report_probe(&probe);
    outcome
}

fn report_failure(message: &str) -> ExitCode {
    error!("{message}");
    ExitCode::FAILURE
}

fn install_logging(logging: &Logging) {
    match logging.subscriber() {
        Ok(subscriber) => {
            if let Err(error) = set_global_default(subscriber) {
                eprintln!("failed to install session logging: {error}");
            }
        }
        Err(error) => eprintln!("{error}"),
    }
    let bridge = LogBridge::builder()
        .repeats_per_window(5)
        .window(Duration::from_secs(1))
        .build();
    if let Err(error) = bridge.install() {
        eprintln!("{error}");
    }
}

fn run(logging: &Logging, launched: Result<Option<Launch>, String>) -> ExitCode {
    install_logging(logging);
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
