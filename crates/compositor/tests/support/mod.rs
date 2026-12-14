use openlde_compositor::{Compositor, CompositorError};

use crate::temporary_compositor::{TemporaryCompositor, temporary_directory};

pub fn start_compositor(name: &str) -> Result<TemporaryCompositor, CompositorError> {
    let directory = temporary_directory(name)?;
    let compositor = Compositor::builder()
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wayland")
        .build();
    TemporaryCompositor::start(compositor, directory)
}
