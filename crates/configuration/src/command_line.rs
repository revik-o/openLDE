use std::env::args;
use std::process::ExitCode;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct CommandLine {
    arguments: Vec<String>,
}

impl CommandLine {
    pub fn new(arguments: Vec<String>) -> Self {
        Self { arguments }
    }

    pub fn from_environment() -> Self {
        Self::new(args().skip(1).collect())
    }

    pub fn version_requested(&self) -> bool {
        self.arguments
            .iter()
            .any(|argument| argument == "--version")
    }

    pub fn version_line(program_name: &str) -> String {
        format!("{program_name} {VERSION}")
    }

    pub fn answer_informational_request(&self, program_name: &str) -> ExitCode {
        if self.version_requested() {
            println!("{}", Self::version_line(program_name));
            return ExitCode::SUCCESS;
        }
        eprintln!("{program_name}: nothing to run yet, see docs/roadmap/tasks.json");
        ExitCode::FAILURE
    }
}
