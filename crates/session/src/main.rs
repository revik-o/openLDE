use std::env::var_os;
use std::path::PathBuf;
use std::process::ExitCode;

use openlde_configuration::CommandLine;
use openlde_session::{LevelFilter, Logging};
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

fn main() -> ExitCode {
    let logging = Logging::builder()
        .state_directory(state_directory())
        .level_filter(LevelFilter::from_environment("OPENLDE_LOG"))
        .build();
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
