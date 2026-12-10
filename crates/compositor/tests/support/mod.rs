use std::path::Path;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::process_runtime_directory;

pub fn start_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let runtime_directory = process_runtime_directory(Path::new(env!("CARGO_TARGET_TMPDIR")), name)
        .map_err(|_| CompositorError::Unavailable)?;
    Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name("wayland")
        .build()
        .start_headless()
}
