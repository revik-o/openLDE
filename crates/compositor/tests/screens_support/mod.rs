use openlde_compositor::{Compositor, CompositorError};
use openlde_window_management::OutputRecord;

use crate::temporary_compositor::{TemporaryCompositor, temporary_directory};

pub fn start_with_outputs(
    name: &str,
    outputs: Vec<OutputRecord>,
) -> Result<TemporaryCompositor, CompositorError> {
    let directory = temporary_directory(name)?;
    let compositor = Compositor::builder()
        .outputs(outputs)
        .socket_name("wayland")
        .runtime_directory(directory.path().to_path_buf())
        .build();
    TemporaryCompositor::start(compositor, directory)
}
