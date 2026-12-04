use crate::{WindowIdentifier, WindowRecord, WindowState};

#[derive(Default)]
pub struct WindowList {
    records: Vec<WindowRecord>,
}

impl WindowList {
    pub fn add(&mut self, record: WindowRecord) {
        self.remove(record.identifier);
        self.records.push(record);
    }

    pub fn remove(&mut self, identifier: WindowIdentifier) -> Option<WindowRecord> {
        let position = self
            .records
            .iter()
            .position(|record| record.identifier == identifier)?;
        Some(self.records.remove(position))
    }

    pub fn raise(&mut self, identifier: WindowIdentifier) -> bool {
        self.remove(identifier)
            .map(|record| self.records.push(record))
            .is_some()
    }

    pub fn set_state(&mut self, identifier: WindowIdentifier, state: WindowState) -> bool {
        self.records
            .iter_mut()
            .find(|record| record.identifier == identifier)
            .map(|record| record.state = state)
            .is_some()
    }

    pub fn bottom_to_top(&self) -> impl Iterator<Item = &WindowRecord> {
        self.records.iter()
    }

    pub fn topmost(&self) -> Option<&WindowRecord> {
        self.records.last()
    }
}
