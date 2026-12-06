use wayland_client::protocol::wl_surface::WlSurface;

use crate::event_log::EventLog;

#[derive(Debug)]
pub(crate) struct SurfaceLogs<Item> {
    watched: Vec<(WlSurface, EventLog<Item>)>,
    focused: Option<EventLog<Item>>,
}

impl<Item> Default for SurfaceLogs<Item> {
    fn default() -> Self {
        Self {
            watched: Vec::new(),
            focused: None,
        }
    }
}

impl<Item: Clone> SurfaceLogs<Item> {
    pub(crate) fn watch(&mut self, surface: WlSurface, log: EventLog<Item>) {
        self.watched.push((surface, log));
    }

    pub(crate) fn enter(&mut self, surface: &WlSurface) {
        self.focused = self
            .watched
            .iter()
            .find(|(watched, _)| watched == surface)
            .or(self.watched.first())
            .map(|(_, log)| log.clone());
    }

    pub(crate) fn leave(&mut self) {
        self.focused = None;
    }

    pub(crate) fn record(&self, item: Item) {
        if let Some(focused) = &self.focused {
            focused.push(item);
        }
    }
}
