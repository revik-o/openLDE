use bon::Builder;
use smithay::input::pointer::CursorImageStatus;
use smithay::utils::{Logical, Point};

use crate::compositor_state::HeadlessState;
use crate::window_registry::Arrangement;

#[derive(Builder, PartialEq)]
pub(crate) struct VisibleState {
    arrangement: Arrangement,
    pointer: Option<Point<f64, Logical>>,
    cursor: CursorImageStatus,
}

impl HeadlessState {
    pub(crate) fn visible_state(&self) -> VisibleState {
        VisibleState::builder()
            .arrangement(self.windows.arrangement())
            .maybe_pointer(self.pointer_location)
            .cursor(self.cursor.drawn_status())
            .build()
    }
}

#[cfg(test)]
mod tests;
