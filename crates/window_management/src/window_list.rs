use crate::{Rectangle, WindowIdentifier, WindowRecord, WindowState};

#[derive(Default)]
pub struct WindowList {
    records: Vec<WindowRecord>,
    focused: Option<WindowIdentifier>,
}

impl WindowList {
    pub fn add(&mut self, record: WindowRecord) {
        let identifier = record.identifier;
        let minimized = record.state == WindowState::Minimized;
        self.take_record(|existing| existing.identifier == identifier);
        self.records.push(record);
        if minimized {
            self.focus_next_after(identifier);
        }
    }

    pub fn remove(&mut self, identifier: WindowIdentifier) -> Option<WindowRecord> {
        let record = self.take_record(|record| record.identifier == identifier)?;
        self.focus_next_after(identifier);
        Some(record)
    }

    pub fn raise(&mut self, identifier: WindowIdentifier) -> bool {
        self.raise_matching(|record| record.identifier == identifier)
    }

    pub fn set_state(&mut self, identifier: WindowIdentifier, state: WindowState) -> bool {
        let Some(record) = self.mutable_record(identifier) else {
            return false;
        };
        record.set_state(state);
        if state == WindowState::Minimized {
            self.focus_next_after(identifier);
        }
        true
    }

    pub fn focus(&mut self, identifier: WindowIdentifier) -> bool {
        let raised = self.raise_matching(|record| {
            record.identifier == identifier && record.state != WindowState::Minimized
        });
        if raised {
            self.focused = Some(identifier);
        }
        raised
    }

    pub fn focused(&self) -> Option<WindowIdentifier> {
        self.focused
    }

    pub fn set_geometry(&mut self, identifier: WindowIdentifier, geometry: Rectangle) -> bool {
        let Some(record) = self.mutable_record(identifier) else {
            return false;
        };
        if record.state == WindowState::Maximized || record.maximized_geometry.is_some() {
            record.maximized_geometry = Some(geometry);
        } else {
            record.floating_geometry = Some(geometry);
        }
        true
    }

    pub fn maximize(
        &mut self,
        identifier: WindowIdentifier,
        usable_area: Rectangle,
    ) -> Option<Rectangle> {
        let record = self.mutable_record(identifier)?;
        record.set_state(WindowState::Maximized);
        record.maximized_geometry = Some(usable_area);
        Some(usable_area)
    }

    pub fn restore(&mut self, identifier: WindowIdentifier) -> Option<Rectangle> {
        let record = self.mutable_record(identifier)?;
        if record.state != WindowState::Maximized && record.maximized_geometry.is_none() {
            return None;
        }
        record.set_state(WindowState::Normal);
        record.floating_geometry
    }

    pub fn geometry(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        self.records
            .iter()
            .find(|record| record.identifier == identifier)
            .and_then(|record| record.maximized_geometry.or(record.floating_geometry))
    }

    pub fn bottom_to_top(&self) -> impl Iterator<Item = &WindowRecord> {
        self.records.iter()
    }

    pub fn topmost(&self) -> Option<&WindowRecord> {
        self.records.last()
    }

    fn mutable_record(&mut self, identifier: WindowIdentifier) -> Option<&mut WindowRecord> {
        self.records
            .iter_mut()
            .find(|record| record.identifier == identifier)
    }

    fn take_record(
        &mut self,
        predicate: impl FnMut(&WindowRecord) -> bool,
    ) -> Option<WindowRecord> {
        let position = self.records.iter().position(predicate)?;
        Some(self.records.remove(position))
    }

    fn raise_matching(&mut self, predicate: impl FnMut(&WindowRecord) -> bool) -> bool {
        self.take_record(predicate)
            .map(|record| self.records.push(record))
            .is_some()
    }

    fn focus_next_after(&mut self, identifier: WindowIdentifier) {
        if self.focused == Some(identifier) {
            self.focused = self
                .records
                .iter()
                .rev()
                .find(|record| record.state != WindowState::Minimized)
                .map(|record| record.identifier);
        }
    }
}
