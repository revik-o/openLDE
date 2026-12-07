use bon::Builder;
use smithay::utils::{Logical, Point};

use crate::compositor_state::HeadlessState;
use crate::pointer_cursor::PointerCursor;
use crate::window_registry::WindowRegistry;

#[derive(Builder)]
pub(crate) struct Scene<'state> {
    pub(crate) windows: &'state WindowRegistry,
    pub(crate) cursor: &'state PointerCursor,
    pub(crate) pointer: Option<Point<f64, Logical>>,
}

impl<'state> Scene<'state> {
    pub(crate) fn assemble(
        windows: &'state WindowRegistry,
        cursor: &'state PointerCursor,
        pointer: Option<Point<f64, Logical>>,
    ) -> Self {
        Self::builder()
            .windows(windows)
            .cursor(cursor)
            .maybe_pointer(pointer)
            .build()
    }
}

impl HeadlessState {
    pub(crate) fn scene(&self) -> Scene<'_> {
        Scene::assemble(&self.windows, &self.cursor, self.pointer_location)
    }
}
