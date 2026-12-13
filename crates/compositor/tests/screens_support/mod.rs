use std::path::Path;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::process_runtime_directory;
use openlde_window_management::OutputRecord;

pub fn start_with_outputs(
    name: &str,
    outputs: Vec<OutputRecord>,
) -> Result<RunningCompositor, CompositorError> {
    let directory = process_runtime_directory(Path::new(env!("CARGO_TARGET_TMPDIR")), name)
        .map_err(|_| CompositorError::Unavailable)?;
    Compositor::builder()
        .outputs(outputs)
        .socket_name("wayland")
        .runtime_directory(directory)
        .build()
        .start_headless()
}
