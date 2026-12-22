use std::fs::read_to_string;
use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::virtual_touchpad::VIRTUAL_TOUCHPAD;

const MISSING: &str = "missing";
const DEVICE_LABEL: &str = "Device:";
const SIZE_LABEL: &str = "Size:";
const DIAGNOSTIC_CHARACTERS: usize = 400;

pub(crate) fn output_file_text(output_directory: &Path, name: &str) -> String {
    read_to_string(output_directory.join(name))
        .map_or_else(|_| MISSING.to_owned(), |text| text.trim_end().to_owned())
}

fn labelled_value<'block>(block: &'block str, label: &str) -> Option<&'block str> {
    block
        .lines()
        .find_map(|line| line.strip_prefix(label))
        .map(str::trim)
}

fn size_of_device(listing: &str, device_name: &str) -> Option<String> {
    listing
        .split("\n\n")
        .find(|block| labelled_value(block, DEVICE_LABEL) == Some(device_name))
        .and_then(|block| labelled_value(block, SIZE_LABEL))
        .map(|size| size.trim_end_matches("mm").to_owned())
}

pub(crate) fn touchpad_size_text() -> InputOutputResult<String> {
    let output = Command::new("libinput")
        .arg("list-devices")
        .stderr(Stdio::piped())
        .output()?;
    let listing = String::from_utf8_lossy(&output.stdout);
    size_of_device(&listing, VIRTUAL_TOUCHPAD.name).ok_or_else(|| {
        let diagnostic: String = format!("{listing}{}", String::from_utf8_lossy(&output.stderr))
            .chars()
            .take(DIAGNOSTIC_CHARACTERS)
            .collect();
        InputOutputError::other(format!(
            "libinput lists no {} ({}): {diagnostic}",
            VIRTUAL_TOUCHPAD.name, output.status
        ))
    })
}
