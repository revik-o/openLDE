use std::env::args;
use std::path::PathBuf;
use std::process::ExitCode;

use openlde_end_to_end_testing::GuestAgent;

fn main() -> ExitCode {
    let arguments: Vec<String> = args().skip(1).collect();
    let (Some(scenario), Some(output)) = (arguments.first(), arguments.get(1)) else {
        eprintln!("usage: scenario_guest <scenario.toml> <output directory>");
        return ExitCode::from(2);
    };
    let agent = GuestAgent::new(PathBuf::from(output));
    let outcome = agent.run(&PathBuf::from(scenario));
    if let Err(error) = &outcome {
        eprintln!("scenario_guest: {error}");
    }
    let _ = agent.power_off();
    if outcome.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
