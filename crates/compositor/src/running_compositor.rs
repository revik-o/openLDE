use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use bon::Builder;
use smithay::reexports::calloop::channel::Sender;

use crate::CompositorError;

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct RunningCompositor {
    socket_path: PathBuf,
    signal: Sender<()>,
    thread: JoinHandle<Result<(), CompositorError>>,
}

impl RunningCompositor {
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    pub fn stop(self) -> Result<(), CompositorError> {
        self.signal
            .send(())
            .map_err(|_| CompositorError::Unavailable)?;
        self.thread
            .join()
            .map_err(|_| CompositorError::Unavailable)?
    }
}
