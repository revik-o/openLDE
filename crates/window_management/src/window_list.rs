use std::collections::BTreeSet;
use std::iter::{once, successors};
use std::mem::take;

use crate::{Placement, Rectangle, Size, WindowIdentifier, WindowRecord, WindowState};

#[derive(Default)]
pub struct WindowList {
    records: Vec<WindowRecord>,
    focused: Option<WindowIdentifier>,
}

impl WindowList {
    pub fn set_parent(&mut self, child: WindowIdentifier, parent: WindowIdentifier) -> bool {
        let (Some(child_position), Some(parent_position)) =
            (self.position(child), self.position(parent))
        else {
            return false;
        };
        if self.is_ancestor(child, parent) {
            return false;
        }
        let Some(record) = self.records.get_mut(child_position) else {
            return false;
        };
        record.parent = Some(parent);
        if child_position < parent_position {
            self.move_above_parent(child, parent);
        }
        true
    }

    pub fn parent_of(&self, identifier: WindowIdentifier) -> Option<WindowIdentifier> {
        self.records.get(self.position(identifier)?)?.parent
    }

    pub fn add(&mut self, record: WindowRecord) {
        let mut record = record;
        let identifier = record.identifier;
        let minimized = record.state == WindowState::Minimized;
        let replaced = self.take_record(|existing| existing.identifier == identifier);
        record.parent = replaced.as_ref().and_then(|previous| previous.parent);
        record.return_place = replaced
            .as_ref()
            .and_then(|previous| previous.return_place.clone());
        self.records.push(record);
        if replaced.is_some() {
            self.raise_with_descendants(identifier);
        }
        if minimized {
            self.focus_next_after(identifier);
        }
    }

    pub fn remove(&mut self, identifier: WindowIdentifier) -> Option<WindowRecord> {
        let record = self.take_record(|record| record.identifier == identifier)?;
        self.records
            .iter_mut()
            .filter(|remaining| remaining.parent == Some(identifier))
            .for_each(|child| child.parent = None);
        self.focus_next_after(identifier);
        Some(record)
    }

    pub fn raise(&mut self, identifier: WindowIdentifier) -> bool {
        if self.position(identifier).is_none() {
            return false;
        }
        self.raise_with_descendants(identifier);
        true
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

    pub fn rename(
        &mut self,
        identifier: WindowIdentifier,
        (title, application_identifier): (String, String),
    ) -> bool {
        let Some(record) = self.mutable_record(identifier) else {
            return false;
        };
        record.title = title;
        record.application_identifier = application_identifier;
        true
    }

    pub fn focus(&mut self, identifier: WindowIdentifier) -> bool {
        let visible = self
            .position(identifier)
            .and_then(|index| self.records.get(index))
            .is_some_and(|record| record.state != WindowState::Minimized);
        if !visible {
            return false;
        }
        self.raise_with_descendants(identifier);
        self.focused = Some(identifier);
        true
    }

    pub fn focused(&self) -> Option<WindowIdentifier> {
        self.focused
    }

    pub fn set_geometry(&mut self, identifier: WindowIdentifier, geometry: Rectangle) -> bool {
        let Some(record) = self.mutable_record(identifier) else {
            return false;
        };
        record.set_geometry(geometry);
        true
    }

    pub fn place_waiting(
        &mut self,
        placement: &Placement,
        mut requested_size: impl FnMut(WindowIdentifier) -> Option<Size>,
    ) {
        let mut occupied = self
            .records
            .iter()
            .filter_map(WindowRecord::geometry)
            .map(|geometry| geometry.origin())
            .collect();
        self.records
            .iter_mut()
            .filter(|record| record.geometry().is_none())
            .for_each(|record| {
                if let Some(size) = requested_size(record.identifier) {
                    let geometry = placement.place_with_occupied_origins(size, &occupied);
                    record.set_geometry(geometry);
                    occupied.insert(geometry.origin());
                }
            });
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

    pub fn fullscreen(
        &mut self,
        identifier: WindowIdentifier,
        output_area: Rectangle,
    ) -> Option<Rectangle> {
        self.mutable_record(identifier)?
            .enter_fullscreen(output_area);
        Some(output_area)
    }

    pub fn restore(&mut self, identifier: WindowIdentifier) -> Option<Rectangle> {
        let record = self.mutable_record(identifier)?;
        if record.state == WindowState::Fullscreen {
            return record.leave_fullscreen();
        }
        if record.state != WindowState::Maximized && record.maximized_geometry.is_none() {
            return None;
        }
        record.set_state(WindowState::Normal);
        record.floating_geometry
    }

    pub fn geometry(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        self.records.get(self.position(identifier)?)?.geometry()
    }

    pub fn bottom_to_top(&self) -> impl Iterator<Item = &WindowRecord> {
        self.records.iter()
    }

    pub fn topmost(&self) -> Option<&WindowRecord> {
        self.records.last()
    }

    fn position(&self, identifier: WindowIdentifier) -> Option<usize> {
        self.records
            .iter()
            .position(|record| record.identifier == identifier)
    }

    pub(crate) fn mutable_records(&mut self) -> impl Iterator<Item = &mut WindowRecord> {
        self.records.iter_mut()
    }

    pub(crate) fn mutable_record(
        &mut self,
        identifier: WindowIdentifier,
    ) -> Option<&mut WindowRecord> {
        let index = self.position(identifier)?;
        self.records.get_mut(index)
    }

    fn take_record(
        &mut self,
        predicate: impl FnMut(&WindowRecord) -> bool,
    ) -> Option<WindowRecord> {
        let position = self.records.iter().position(predicate)?;
        Some(self.records.remove(position))
    }

    fn is_ancestor(&self, candidate: WindowIdentifier, descendant: WindowIdentifier) -> bool {
        successors(Some(descendant), |current| self.parent_of(*current))
            .take(self.records.len())
            .any(|ancestor| ancestor == candidate)
    }

    fn is_descendant_of(&self, record: &WindowRecord, ancestor: WindowIdentifier) -> bool {
        let Some(parent) = record.parent else {
            return false;
        };
        self.is_ancestor(ancestor, parent)
    }

    fn take_subtree(&mut self, root: WindowIdentifier) -> Vec<WindowRecord> {
        let descendants: BTreeSet<WindowIdentifier> = self
            .records
            .iter()
            .filter(|record| self.is_descendant_of(record, root))
            .map(|record| record.identifier)
            .collect();
        let Some(root_record) = self.take_record(|record| record.identifier == root) else {
            return Vec::new();
        };
        let (descendant_records, remaining): (Vec<_>, Vec<_>) = take(&mut self.records)
            .into_iter()
            .partition(|record| descendants.contains(&record.identifier));
        self.records = remaining;
        once(root_record).chain(descendant_records).collect()
    }

    fn move_above_parent(&mut self, child: WindowIdentifier, parent: WindowIdentifier) {
        let subtree = self.take_subtree(child);
        let prefix_length = self
            .records
            .iter()
            .rposition(|record| self.is_ancestor(parent, record.identifier))
            .map_or(self.records.len(), |index| index.saturating_add(1));
        let mut remaining = take(&mut self.records).into_iter();
        let mut reordered: Vec<WindowRecord> = remaining.by_ref().take(prefix_length).collect();
        reordered.extend(subtree);
        reordered.extend(remaining);
        self.records = reordered;
    }

    fn raise_with_descendants(&mut self, identifier: WindowIdentifier) {
        let subtree = self.take_subtree(identifier);
        self.records.extend(subtree);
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
