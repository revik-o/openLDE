use std::process::ExitCode;

use openlde_configuration::CommandLine;

fn main() -> ExitCode {
    CommandLine::from_environment().answer_informational_request("xdg-desktop-portal-openlde")
}
