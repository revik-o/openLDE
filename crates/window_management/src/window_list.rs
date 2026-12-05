use crate::{WindowIdentifier, WindowRecord, WindowState};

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
        let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.identifier == identifier)
        else {
            return false;
        };
        record.state = state;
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

    pub fn bottom_to_top(&self) -> impl Iterator<Item = &WindowRecord> {
        self.records.iter()
    }

    pub fn topmost(&self) -> Option<&WindowRecord> {
        self.records.last()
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
