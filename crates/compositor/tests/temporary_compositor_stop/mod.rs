use openlde_compositor::CompositorError;

use crate::temporary_compositor::TemporaryCompositor;

impl TemporaryCompositor {
    pub fn stop(self) -> Result<(), CompositorError> {
        self.running.stop()
    }
}
