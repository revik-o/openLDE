use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, Eq, PartialEq)]
pub struct TimedInputEvent {
    pub offset_microseconds: u64,
    pub event_type: u16,
    pub code: u16,
    pub value: i32,
}
