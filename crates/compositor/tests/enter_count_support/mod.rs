use openlde_end_to_end_testing::{PointerEvent, TestWindow};

pub fn enter_count(window: &TestWindow) -> usize {
    window
        .pointer_events()
        .iter()
        .filter(|event| matches!(event, PointerEvent::Enter { .. }))
        .count()
}
