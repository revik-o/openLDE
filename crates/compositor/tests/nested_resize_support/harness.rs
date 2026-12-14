use std::env::{args, var};
use std::io::stdin;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, exit};
use std::thread::spawn;
use std::time::Duration;

use openlde_compositor::Compositor;
use smithay::reexports::calloop::channel::channel;

use super::hosted_run::HOSTED_SCENARIO;
use super::selection::selected;
use super::waiting::exit_after;

pub type Scenario = (&'static str, fn() -> Result<(), String>);
type Hosted = fn(&str) -> Result<(), String>;

const HOSTED_TIMEOUT: Duration = Duration::from_secs(120);

pub fn serve_nested(
    observe: impl FnOnce(&Path) -> Result<(), String> + Send + 'static,
) -> Result<(), String> {
    exit_after(HOSTED_TIMEOUT);
    let runtime_directory = var("XDG_RUNTIME_DIR").map_err(|error| format!("{error:?}"))?;
    let nested = Compositor::builder()
        .runtime_directory(PathBuf::from(runtime_directory))
        .socket_name("nested")
        .build()
        .start_nested()
        .map_err(|error| format!("{error:?}"))?;
    let socket_path = nested.socket_path().to_path_buf();
    spawn(move || {
        if let Err(message) = observe(&socket_path) {
            eprintln!("{message}");
            exit(1);
        }
    });
    let (sender, shutdown) = channel();
    spawn(move || {
        stdin().lines().for_each(|_| {});
        sender.send(()).ok();
    });
    nested
        .run_until(shutdown)
        .map_err(|error| format!("{error:?}"))
}

fn report((name, run): &Scenario) -> bool {
    let outcome = run();
    match &outcome {
        Ok(()) => println!("test {name} ... ok"),
        Err(message) => println!("test {name} ... FAILED\n{message}"),
    }
    outcome.is_err()
}

pub fn run_suite(source: &str, scenarios: &[Scenario], hosted: Hosted) -> ExitCode {
    if let Ok(scenario) = var(HOSTED_SCENARIO) {
        return hosted(&scenario).map_or_else(
            |message| {
                eprintln!("{message}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
    }
    let arguments: Vec<String> = args().skip(1).collect();
    let names: Vec<&str> = scenarios.iter().map(|(name, _)| *name).collect();
    let chosen = selected(source, &names, &arguments);
    let failures = scenarios
        .iter()
        .filter(|(name, _)| chosen.contains(name))
        .filter(|scenario| report(scenario))
        .count();
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
