use openlde_configuration::{BackendChoice, CommandLine, CommandLineError, SessionOptions};

fn parse_session_options(arguments: &[&str]) -> Result<SessionOptions, CommandLineError> {
    let owned_arguments = arguments
        .iter()
        .map(|argument| (*argument).to_string())
        .collect();
    CommandLine::new(owned_arguments).session_options()
}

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

#[test]
fn nested_option_selects_the_nested_backend() {
    let options = parse_session_options(&["--nested"]).expect("nested option should parse");
    assert_eq!(options.backend(), BackendChoice::Nested);
    assert_eq!(options.socket_name(), None);
    assert!(!options.safe_mode());
}

#[test]
fn headless_option_selects_the_headless_backend() {
    let options = parse_session_options(&["--headless"]).expect("headless option should parse");
    let expected = SessionOptions::builder()
        .backend(BackendChoice::Headless)
        .safe_mode(false)
        .build();
    assert_eq!(options, expected);
}

#[test]
fn drm_socket_and_safe_mode_options_are_parsed() {
    let options = parse_session_options(&["--drm", "--socket", "wayland-7", "--safe-mode"])
        .expect("drm, socket and safe mode options should parse");
    let expected = SessionOptions::builder()
        .backend(BackendChoice::Drm)
        .socket_name("wayland-7")
        .safe_mode(true)
        .build();
    assert_eq!(options, expected);
    assert_eq!(options.socket_name(), Some("wayland-7"));
    assert!(options.safe_mode());
}

#[test]
fn unknown_option_is_reported_with_usage() {
    let result = parse_session_options(&["--unknown-flag"]);
    assert!(result.is_err(), "expected an error for an unknown option");
    if let Err(error) = result {
        let rendered = error.to_string();
        assert!(
            rendered.contains("--unknown-flag"),
            "error should name the unknown option, got: {rendered}"
        );
        let usage = error.usage_text();
        let required_options = [
            "--nested",
            "--headless",
            "--drm",
            "--socket",
            "--safe-mode",
            "--version",
            "--help",
        ];
        assert!(
            required_options.iter().all(|option| usage.contains(option)),
            "usage text should list all supported options, got: {usage}"
        );
    }
}

#[test]
fn missing_socket_name_is_reported_with_usage() {
    let result = parse_session_options(&["--socket"]);
    assert!(
        result.is_err(),
        "expected an error when --socket has no value"
    );
    if let Err(error) = result {
        let usage = error.usage_text();
        assert!(
            usage.contains("--socket"),
            "usage text should mention --socket, got: {usage}"
        );
    }
}
