use bon::Builder;

use crate::output_removal::{OutputRemoval, fitted, holds_centre, overlaps};
use crate::{Rectangle, WindowIdentifier, WindowList, WindowRecord, WindowState};

#[derive(Builder, Clone, Debug, PartialEq, Eq)]
pub struct OutputReturn {
    pub output: String,
    pub area: Rectangle,
    pub usable_area: Rectangle,
}

#[derive(Builder, Clone, Debug)]
pub(crate) struct ReturnPlace {
    output: String,
    offset: Option<(i32, i32)>,
    maximized: bool,
    fullscreen: bool,
}

impl ReturnPlace {
    fn returned(&self, floating: Rectangle, area: Rectangle) -> Rectangle {
        let Some((right, down)) = self.offset else {
            return floating;
        };
        let carried = Rectangle {
            x: area.x.saturating_add(right),
            y: area.y.saturating_add(down),
            ..floating
        };
        if overlaps(carried, area) {
            carried
        } else {
            fitted(carried, area)
        }
    }
}

fn on_removed_output(covering: Option<Rectangle>, removal: &OutputRemoval) -> bool {
    covering.is_some_and(|covering| holds_centre(removal.removed, covering))
}

impl WindowRecord {
    pub(crate) fn loses_place(&self, removal: &OutputRemoval) -> bool {
        let displaced =
            |frame: Option<Rectangle>| frame.is_some_and(|frame| removal.displaces(frame));
        displaced(self.geometry())
            || self.fullscreen_geometry.is_some()
                && (on_removed_output(self.maximized_geometry, removal)
                    || displaced(self.floating_geometry))
    }

    pub(crate) fn remember_return_place(&mut self, removal: &OutputRemoval) {
        if self.return_place.is_some() {
            return;
        }
        let offset = self
            .floating_geometry
            .filter(|&floating| removal.displaces(floating))
            .map(|floating| {
                (
                    floating.x.saturating_sub(removal.removed.x),
                    floating.y.saturating_sub(removal.removed.y),
                )
            });
        let place = ReturnPlace::builder()
            .output(removal.removed_output.clone())
            .maybe_offset(offset)
            .maximized(on_removed_output(self.maximized_geometry, removal))
            .fullscreen(on_removed_output(self.fullscreen_geometry, removal))
            .build();
        self.return_place = Some(place);
    }

    fn follow_return(&mut self, change: &OutputReturn) -> Option<(WindowIdentifier, Rectangle)> {
        let place = self
            .return_place
            .take_if(|place| place.output == change.output)?;
        let before = self.geometry();
        self.floating_geometry = self
            .floating_geometry
            .map(|floating| place.returned(floating, change.area));
        if place.maximized {
            self.maximized_geometry = Some(change.usable_area);
            if self.state == WindowState::Normal {
                self.state = WindowState::Maximized;
            }
        }
        if place.fullscreen {
            self.fullscreen_geometry = Some(change.area);
        }
        let after = self.geometry()?;
        (before != Some(after)).then_some((self.identifier, after))
    }
}

impl WindowList {
    pub fn follow_output_return(
        &mut self,
        change: OutputReturn,
    ) -> Vec<(WindowIdentifier, Rectangle)> {
        self.mutable_records()
            .filter_map(move |record| record.follow_return(&change))
            .collect()
    }

    pub fn forget_return_place(&mut self, identifier: WindowIdentifier) {
        if let Some(record) = self.mutable_record(identifier) {
            record.return_place = None;
        }
    }
}
