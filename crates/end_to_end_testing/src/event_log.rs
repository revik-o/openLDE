use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Clone, Debug)]
pub(crate) struct EventLog<Item> {
    items: Arc<Mutex<Vec<Item>>>,
}

impl<Item> Default for EventLog<Item> {
    fn default() -> Self {
        Self {
            items: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl<Item: Clone> EventLog<Item> {
    pub(crate) fn snapshot(&self) -> Vec<Item> {
        self.lock().clone()
    }

    pub(crate) fn push(&self, item: Item) {
        self.lock().push(item);
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Item>> {
        self.items.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
