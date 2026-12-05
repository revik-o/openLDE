use std::any::Any;
use std::sync::Weak;

pub fn alive_count(registry_states: &[Weak<dyn Any + Send + Sync>]) -> usize {
    registry_states
        .iter()
        .filter(|registry_state| registry_state.upgrade().is_some())
        .count()
}
