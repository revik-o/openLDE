use openlde_compositor::{Compositor, CompositorError, HeadlessOutput};
use openlde_window_management::OutputRecord;

use crate::temporary_compositor::{TemporaryCompositor, temporary_directory};

pub fn start_with_outputs(
    name: &str,
    outputs: Vec<OutputRecord>,
) -> Result<TemporaryCompositor, CompositorError> {
    start_screens(name, (Some(outputs), None))
}

pub fn start_screens(
    name: &str,
    (outputs, capture): (Option<Vec<OutputRecord>>, Option<HeadlessOutput>),
) -> Result<TemporaryCompositor, CompositorError> {
    let directory = temporary_directory(name)?;
    let compositor = Compositor::builder()
        .maybe_outputs(outputs)
        .maybe_headless_output(capture)
        .socket_name("wayland")
        .runtime_directory(directory.path().to_path_buf())
        .build();
    TemporaryCompositor::start(compositor, directory)
}
