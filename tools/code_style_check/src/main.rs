use std::env::{args, current_dir};
use std::process::ExitCode;

use code_style_check::check_run::run_all_checks;
use code_style_check::public_interface_rule::{BLOCK_START, expected_interface};

const USAGE: &str = "usage: code_style_check [--print-interface <crate directory>]";

fn main() -> ExitCode {
    let arguments: Vec<String> = args().skip(1).collect();
    let outcome = match arguments.as_slice() {
        [] => check_workspace(),
        [flag, crate_directory] if flag == "--print-interface" => print_interface(crate_directory),
        _ => Err(USAGE.to_string()),
    };
    outcome.unwrap_or_else(|error| {
        eprintln!("code_style_check: {error}");
        ExitCode::from(2)
    })
}

fn check_workspace() -> Result<ExitCode, String> {
    let root = current_dir().map_err(|error| format!("no working directory: {error}"))?;
    let violations = run_all_checks(&root)?;
    violations
        .iter()
        .for_each(|violation| println!("{violation}"));
    if violations.is_empty() {
        println!("code_style_check: no violations");
        return Ok(ExitCode::SUCCESS);
    }
    println!("code_style_check: {} violations", violations.len());
    Ok(ExitCode::FAILURE)
}

fn print_interface(crate_directory: &str) -> Result<ExitCode, String> {
    let root = current_dir().map_err(|error| format!("no working directory: {error}"))?;
    let lines = expected_interface(&root, crate_directory)?;
    println!("{BLOCK_START}");
    lines.iter().for_each(|line| println!("{line}"));
    println!("```");
    Ok(ExitCode::SUCCESS)
}
