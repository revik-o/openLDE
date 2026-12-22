use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::ImageBuffer;
use crate::expected_value::ExpectedValue;
use crate::frame_properties::{frame_size_text, uniform_colour_text};
use crate::guest_input_observation::{output_file_text, touchpad_size_text};
use crate::guest_processes::process_is_running;
use crate::guest_session::GuestSession;

const OUTPUT_FILE_PREFIX: &str = "output_file:";
const PROCESS_RUNNING_PREFIX: &str = "process_running:";
const MISSING: &str = "missing";
const NO_FRAME: &str = "no frame";

fn command_output(program: &str, arguments: &[&str]) -> InputOutputResult<String> {
    let output = Command::new(program)
        .args(arguments)
        .stderr(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err(InputOutputError::other(format!(
            "{program} exited with {}",
            output.status
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn session_property(property: &str) -> InputOutputResult<String> {
    let session = command_output(
        "loginctl",
        &["show-seat", "seat0", "--property=ActiveSession", "--value"],
    )?;
    command_output(
        "loginctl",
        &[
            "show-session",
            &session,
            &format!("--property={property}"),
            "--value",
        ],
    )
}

fn console_is_text() -> InputOutputResult<bool> {
    let mode = command_output("kbd_mode", &[])?;
    Ok(mode.contains("Unicode") || mode.contains("xlate"))
}

fn device_text(equals: &ExpectedValue) -> String {
    match equals {
        ExpectedValue::Text(path) if Path::new(path).exists() => path.clone(),
        _ => MISSING.to_owned(),
    }
}

fn frame_text(session: &GuestSession, describe: fn(&ImageBuffer) -> String) -> String {
    session
        .last_frame()
        .map_or_else(|| NO_FRAME.to_owned(), describe)
}

fn text_result(result: InputOutputResult<String>) -> ExpectedValue {
    ExpectedValue::Text(result.unwrap_or_else(|error| error.to_string()))
}

fn file_or_unsupported(property: &str, session: &GuestSession) -> ExpectedValue {
    if let Some(name) = property.strip_prefix(PROCESS_RUNNING_PREFIX) {
        return process_is_running(name).map_or_else(
            |error| ExpectedValue::Text(error.to_string()),
            ExpectedValue::Boolean,
        );
    }
    ExpectedValue::Text(property.strip_prefix(OUTPUT_FILE_PREFIX).map_or_else(
        || format!("unsupported property {property}"),
        |name| output_file_text(session.output_directory(), name),
    ))
}

pub(crate) fn observe(
    property: &str,
    equals: &ExpectedValue,
    session: &GuestSession,
) -> ExpectedValue {
    match property {
        "guest_device_exists" => ExpectedValue::Text(device_text(equals)),
        "active_session_user" => text_result(session_property("Name")),
        "active_session_seat" => text_result(session_property("Seat")),
        "frame_size" => ExpectedValue::Text(frame_text(session, frame_size_text)),
        "frame_uniform_colour" => ExpectedValue::Text(frame_text(session, uniform_colour_text)),
        "process_exit_code" => session.last_exit_code().map_or_else(
            || ExpectedValue::Text("no process exited".to_owned()),
            ExpectedValue::Integer,
        ),
        "console_active" => console_is_text().map_or_else(
            |error| ExpectedValue::Text(error.to_string()),
            ExpectedValue::Boolean,
        ),
        "touchpad_size_millimetres" => text_result(touchpad_size_text()),
        _ => file_or_unsupported(property, session),
    }
}
