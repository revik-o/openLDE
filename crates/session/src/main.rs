use std::env::var_os;
use std::panic::{catch_unwind, resume_unwind, take_hook};
use std::path::PathBuf;
use std::process::ExitCode;

use openlde_configuration::CommandLine;
use openlde_session::{CrashReport, LevelFilter, Logging};
use tracing::subscriber::set_global_default;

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

fn run(logging: &Logging) -> ExitCode {
    match logging.subscriber() {
        Ok(subscriber) => {
            if let Err(error) = set_global_default(subscriber) {
                eprintln!("failed to install session logging: {error}");
            }
        }
        Err(error) => eprintln!("{error}"),
    }
    CommandLine::from_environment().answer_informational_request("openlde")
}

fn main() -> ExitCode {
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
    let outcome = catch_unwind(|| run(&logging));
    drop(take_hook());
    outcome.unwrap_or_else(|payload| resume_unwind(payload))
}
