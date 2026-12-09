use std::env::{var, var_os};
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread::Builder as ThreadBuilder;

use openlde_input::TerminalChoice;
use openlde_session::SessionEnvironment;
use tracing::warn;

const TERMINAL_VARIABLE: &str = "TERMINAL";
const SIGNAL_RESTORER: &str = "env";
const RESTORE_TERMINATION: &str = "--default-signal=TERM";
const THREAD_NAME: &str = "openlde-terminal";

pub(crate) fn terminal_launcher(environment: SessionEnvironment) -> Option<Box<dyn Fn() + Send>> {
    let Some(program) = installed_terminal() else {
        warn!("no terminal program is installed; Super+Return opens nothing");
        return None;
    };
    Some(Box::new(move || {
        launch(terminal_command(&environment, &program));
    }))
}

fn installed_terminal() -> Option<OsString> {
    var_os(TERMINAL_VARIABLE)
        .filter(|preferred| preferred.to_str().is_none())
        .or_else(|| listed_terminal().map(PathBuf::into_os_string))
}

fn listed_terminal() -> Option<PathBuf> {
    TerminalChoice::builder()
        .preferred(var(TERMINAL_VARIABLE).ok())
        .search_path(var_os("PATH").unwrap_or_default())
        .build()
        .program()
}

fn terminal_command(environment: &SessionEnvironment, program: &OsStr) -> Command {
    let mut command = environment.command(SIGNAL_RESTORER);
    command
        .arg(RESTORE_TERMINATION)
        .arg(program)
        .stdin(Stdio::null());
    command
}

fn launch(mut command: Command) {
    let started = ThreadBuilder::new()
        .name(THREAD_NAME.to_owned())
        .spawn(move || {
            if let Err(error) = command.status() {
                warn!("cannot start the terminal: {error}");
            }
        });
    if let Err(error) = started {
        warn!("cannot start the {THREAD_NAME} thread: {error}");
    }
}
