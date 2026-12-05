use std::fs::create_dir_all;
use std::path::Path;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};

pub fn start_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let runtime_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    create_dir_all(&runtime_directory).map_err(|_| CompositorError::Unavailable)?;
    Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name("wayland")
        .build()
        .start_headless()
}
