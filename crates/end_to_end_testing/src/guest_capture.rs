use std::env::var_os;
use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::ImageBuffer;
use crate::OutputCapture;
use crate::path_wait::wait_for_path;

const SOCKET_DEADLINE: Duration = Duration::from_secs(60);

pub(crate) fn compositor_socket_name(process_identifier: u32) -> String {
    format!("openlde-{process_identifier}")
}

pub(crate) fn compositor_socket_path(process_identifier: u32) -> InputOutputResult<PathBuf> {
    let runtime_directory = var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| InputOutputError::other("XDG_RUNTIME_DIR is not set"))?;
    Ok(PathBuf::from(runtime_directory).join(compositor_socket_name(process_identifier)))
}

pub(crate) fn capture_frame(socket_path: &Path) -> InputOutputResult<ImageBuffer> {
    wait_for_path(socket_path, SOCKET_DEADLINE, "the compositor socket")?;
    let capture = OutputCapture::connect(socket_path)
        .map_err(|error| InputOutputError::other(format!("cannot connect: {error:?}")))?;
    let output_name = capture
        .output_names()
        .into_iter()
        .next()
        .ok_or_else(|| InputOutputError::other("the compositor announced no output"))?;
    capture
        .capture(&output_name)
        .map_err(|error| InputOutputError::other(format!("cannot capture: {error:?}")))
}
