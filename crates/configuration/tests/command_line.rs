use openlde_configuration::CommandLine;

#[test]
fn recognises_a_version_request_anywhere_in_the_arguments() {
    let command_line = CommandLine::new(vec!["--nested".to_string(), "--version".to_string()]);
    assert!(command_line.version_requested());
}

#[test]
fn ignores_other_arguments() {
    let command_line = CommandLine::new(vec!["--nested".to_string()]);
    assert!(!command_line.version_requested());
}

#[test]
fn version_line_names_the_program_and_the_workspace_version() {
    assert_eq!(
        CommandLine::version_line("openlde"),
        format!("openlde {}", env!("CARGO_PKG_VERSION"))
    );
}
