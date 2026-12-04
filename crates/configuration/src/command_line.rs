use std::env::args;
use std::process::ExitCode;

use bon::Builder;

use crate::command_line_error::usage_text;
use crate::{BackendChoice, CommandLineError, SessionOptions};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Builder)]
struct ParserState {
    backend: BackendChoice,
    socket_name: Option<String>,
    safe_mode: bool,
    pending_socket: bool,
}

impl ParserState {
    fn consume(mut self, argument: &str) -> Result<Self, CommandLineError> {
        if self.pending_socket {
            self.socket_name = Some(argument.to_string());
            self.pending_socket = false;
            return Ok(self);
        }
        match argument {
            "--nested" => self.backend = BackendChoice::Nested,
            "--headless" => self.backend = BackendChoice::Headless,
            "--drm" => self.backend = BackendChoice::Drm,
            "--socket" => self.pending_socket = true,
            "--safe-mode" => self.safe_mode = true,
            "--version" | "--help" => (),
            _ => return Err(CommandLineError::UnknownOption(argument.to_string())),
        }
        Ok(self)
    }
}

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

    pub fn session_options(&self) -> Result<SessionOptions, CommandLineError> {
        let state = self.arguments.iter().try_fold(
            ParserState::builder()
                .backend(BackendChoice::Automatic)
                .maybe_socket_name(None)
                .safe_mode(false)
                .pending_socket(false)
                .build(),
            |state, argument| state.consume(argument),
        )?;
        if state.pending_socket {
            return Err(CommandLineError::MissingSocketName);
        }
        let builder = SessionOptions::builder()
            .backend(state.backend)
            .maybe_socket_name(state.socket_name)
            .safe_mode(state.safe_mode);
        Ok(builder.build())
    }

    pub fn version_line(program_name: &str) -> String {
        format!("{program_name} {VERSION}")
    }

    pub fn answer_informational_request(&self, program_name: &str) -> ExitCode {
        if self.version_requested() {
            println!("{}", Self::version_line(program_name));
            return ExitCode::SUCCESS;
        }
        if self.arguments.iter().any(|argument| argument == "--help") {
            println!("{}", Self::usage_text(program_name));
            return ExitCode::SUCCESS;
        }
        if let Err(error) = self.session_options() {
            eprintln!("{program_name}: {error}");
            return ExitCode::FAILURE;
        }
        eprintln!("{program_name}: nothing to run yet, see docs/roadmap/tasks.json");
        ExitCode::FAILURE
    }

    fn usage_text(program_name: &str) -> String {
        usage_text(program_name)
    }
}
