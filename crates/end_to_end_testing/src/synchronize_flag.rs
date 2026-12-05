use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use wayland_client::backend::protocol::Message;
use wayland_client::backend::{Backend, ObjectData, ObjectId};

#[derive(Debug, Default)]
pub(crate) struct SynchronizeFlag {
    done: AtomicBool,
}

impl SynchronizeFlag {
    pub(crate) fn is_done(&self) -> bool {
        self.done.load(Ordering::Relaxed)
    }
}

impl ObjectData for SynchronizeFlag {
    fn event(
        self: Arc<Self>,
        _backend: &Backend,
        _message: Message<ObjectId, OwnedFd>,
    ) -> Option<Arc<dyn ObjectData>> {
        self.done.store(true, Ordering::Relaxed);
        None
    }

    fn destroyed(&self, _object_id: ObjectId) {}
}
