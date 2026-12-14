use bon::Builder;

use crate::{Rectangle, WindowIdentifier, WindowList, WindowRecord};

#[derive(Builder, Clone, Debug, PartialEq, Eq)]
pub struct OutputRemoval {
    pub removed: Rectangle,
    pub destination: Rectangle,
    #[builder(default)]
    pub removed_output: String,
    #[builder(default)]
    pub shifted: Vec<(Rectangle, Rectangle)>,
}

impl OutputRemoval {
    fn displaces(&self, frame: Rectangle) -> bool {
        holds_centre(self.removed, frame) || overlaps(frame, self.removed) && self.strands(frame)
    }

    fn strands(&self, frame: Rectangle) -> bool {
        let carried = self.relocated(frame);
        !self
            .shifted
            .iter()
            .any(|&(_, after)| overlaps(carried, after))
    }

    fn relocated(&self, frame: Rectangle) -> Rectangle {
        if holds_centre(self.removed, frame) {
            let carried = translated(frame, (self.removed, self.destination));
            return fitted(carried, self.destination);
        }
        self.shifted
            .iter()
            .find(|(before, _)| holds_centre(*before, frame))
            .map_or(frame, |&shift| translated(frame, shift))
    }

    fn refilled(&self, maximized: Rectangle) -> Rectangle {
        if holds_centre(self.removed, maximized) {
            self.destination
        } else {
            self.relocated(maximized)
        }
    }
}

impl WindowList {
    pub fn follow_output_removal(
        &mut self,
        change: OutputRemoval,
    ) -> Vec<(WindowIdentifier, Rectangle)> {
        let records: Vec<WindowRecord> = self.bottom_to_top().cloned().collect();
        records
            .into_iter()
            .filter_map(move |record| self.follow_record(&record, &change))
            .collect()
    }

    fn follow_record(
        &mut self,
        record: &WindowRecord,
        change: &OutputRemoval,
    ) -> Option<(WindowIdentifier, Rectangle)> {
        let identifier = record.identifier;
        let before = record.geometry()?;
        if change.displaces(before)
            && let Some(remembered) = self.mutable_record(identifier)
        {
            remembered.remember_return_place(change);
        }
        match record.maximized_geometry {
            Some(maximized) => {
                if let Some(floating) = self.restore(identifier) {
                    self.set_geometry(identifier, change.relocated(floating));
                }
                self.maximize(identifier, change.refilled(maximized));
                self.set_state(identifier, record.state);
            }
            None => {
                self.set_geometry(identifier, change.relocated(before));
            }
        }
        let after = self.geometry(identifier)?;
        (after != before).then_some((identifier, after))
    }
}

fn holds_centre(area: Rectangle, frame: Rectangle) -> bool {
    let middle = |start: i32, length: i32| f64::from(start) + f64::from(length) / 2.0;
    area.contains(middle(frame.x, frame.width), middle(frame.y, frame.height))
}

pub(crate) fn overlaps(first: Rectangle, second: Rectangle) -> bool {
    first.x < second.x.saturating_add(second.width)
        && second.x < first.x.saturating_add(first.width)
        && first.y < second.y.saturating_add(second.height)
        && second.y < first.y.saturating_add(first.height)
}

fn translated(frame: Rectangle, (origin, target): (Rectangle, Rectangle)) -> Rectangle {
    Rectangle {
        x: frame.x.saturating_add(target.x.saturating_sub(origin.x)),
        y: frame.y.saturating_add(target.y.saturating_sub(origin.y)),
        ..frame
    }
}

pub(crate) fn fitted(frame: Rectangle, area: Rectangle) -> Rectangle {
    let along = |position: i32, length: i32, (start, available): (i32, i32)| {
        let last = start.saturating_add(available).saturating_sub(length);
        position.min(last).max(start)
    };
    Rectangle {
        x: along(frame.x, frame.width, (area.x, area.width)),
        y: along(frame.y, frame.height, (area.y, area.height)),
        ..frame
    }
}
