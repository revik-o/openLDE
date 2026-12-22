use std::collections::HashMap;
use std::env::args;
use std::path::PathBuf;
use std::process::ExitCode;

use openlde_end_to_end_testing::ScenarioRunner;

const USAGE: &str = "usage: scenario_runner --image <qcow2> --scenario <toml> --output <directory>";

fn options() -> HashMap<String, String> {
    let arguments: Vec<String> = args().skip(1).collect();
    let (pairs, _) = arguments.as_chunks::<2>();
    pairs
        .iter()
        .map(|[name, value]| (name.clone(), value.clone()))
        .collect()
}

fn runner_from(options: &HashMap<String, String>) -> Option<ScenarioRunner> {
    Some(
        ScenarioRunner::builder()
            .image(PathBuf::from(options.get("--image")?))
            .scenario_path(PathBuf::from(options.get("--scenario")?))
            .output_directory(PathBuf::from(options.get("--output")?))
            .build(),
    )
}

fn main() -> ExitCode {
    let Some(runner) = runner_from(&options()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match runner.run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("scenario_runner: {error}");
            ExitCode::from(2)
        }
    }
}
