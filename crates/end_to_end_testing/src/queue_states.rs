use std::any::Any;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use wayland_client::Proxy;

type WeakState = Weak<dyn Any + Send + Sync>;

#[derive(Clone, Debug, Default)]
pub(crate) struct QueueStates {
    states: Arc<Mutex<Vec<WeakState>>>,
}

impl QueueStates {
    pub(crate) fn observe(&self, proxy: &impl Proxy) {
        if let Some(object_data) = proxy.object_data() {
            let state: Arc<dyn Any + Send + Sync> = object_data.clone();
            self.lock().push(Arc::downgrade(&state));
        }
    }

    pub(crate) fn snapshot(&self) -> Vec<WeakState> {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<WeakState>> {
        self.states.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
