use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender as ReplySender, channel};
use std::thread::JoinHandle;

use bon::Builder;
use smithay::reexports::calloop::channel::Sender;

use crate::{CompositorError, SurfaceSnapshot};

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct RunningCompositor {
    socket_path: PathBuf,
    signal: Sender<()>,
    snapshots: Sender<ReplySender<Vec<SurfaceSnapshot>>>,
    thread: JoinHandle<Result<(), CompositorError>>,
}

impl RunningCompositor {
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    pub fn surface_snapshots(&self) -> Result<Vec<SurfaceSnapshot>, CompositorError> {
        let (sender, receiver) = channel();
        self.snapshots
            .send(sender)
            .map_err(|_| CompositorError::Unavailable)?;
        receiver.recv().map_err(|_| CompositorError::Unavailable)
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
