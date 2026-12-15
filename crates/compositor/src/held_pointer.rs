use smithay::input::pointer::GrabStartData;
use smithay::utils::{Logical, Point};

use crate::compositor_state::HeadlessState;
use crate::pointer_handling::Focus;

pub(crate) trait HeldPointer: Send + 'static {
    fn focus(
        &self,
        _state: &HeadlessState,
        _start_data: &GrabStartData<HeadlessState>,
    ) -> Option<Focus> {
        None
    }

    fn follow(&self, _state: &mut HeadlessState, _travelled: Point<f64, Logical>) {}

    fn finish(&self, _state: &mut HeadlessState) {}

    fn ends_with_starting_button(&self) -> bool {
        true
    }
}
