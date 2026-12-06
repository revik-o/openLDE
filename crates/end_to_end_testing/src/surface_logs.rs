use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use wayland_client::protocol::wl_surface::WlSurface;

use crate::event_log::EventLog;

type Watched<Item> = Vec<(WlSurface, EventLog<Item>)>;

#[derive(Clone, Debug)]
pub(crate) struct SurfaceLogs<Item> {
    watched: Arc<Mutex<Watched<Item>>>,
    focused: Option<EventLog<Item>>,
}

impl<Item> Default for SurfaceLogs<Item> {
    fn default() -> Self {
        Self {
            watched: Arc::default(),
            focused: None,
        }
    }
}

impl<Item: Clone> SurfaceLogs<Item> {
    pub(crate) fn watch(&self, surface: WlSurface, log: EventLog<Item>) {
        self.lock().push((surface, log));
    }

    pub(crate) fn enter(&mut self, surface: &WlSurface) {
        let watched = self.lock();
        let found = watched
            .iter()
            .find(|(candidate, _)| candidate == surface)
            .or(watched.first())
            .map(|(_, log)| log.clone());
        drop(watched);
        self.focused = found;
    }

    pub(crate) fn leave(&mut self) {
        self.focused = None;
    }

    pub(crate) fn record(&self, item: Item) {
        if let Some(focused) = &self.focused {
            focused.push(item);
        }
    }

    fn lock(&self) -> MutexGuard<'_, Watched<Item>> {
        self.watched.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
