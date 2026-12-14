use std::ops::Deref;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::runtime_directory;
use tempfile::TempDir;

pub struct TemporaryCompositor {
    pub running: RunningCompositor,
    _runtime_directory: TempDir,
}

impl TemporaryCompositor {
    pub fn start(compositor: Compositor, directory: TempDir) -> Result<Self, CompositorError> {
        Ok(Self {
            running: compositor.start_headless()?,
            _runtime_directory: directory,
        })
    }
}

impl Deref for TemporaryCompositor {
    type Target = RunningCompositor;

    fn deref(&self) -> &RunningCompositor {
        &self.running
    }
}

pub fn temporary_directory(name: &str) -> Result<TempDir, CompositorError> {
    runtime_directory(&format!("openlde-{name}-")).map_err(|_| CompositorError::Unavailable)
}
