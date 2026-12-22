use std::iter::once;

use evdev::{AbsoluteAxisCode, EventType, KeyCode, SynchronizationCode};

use crate::timed_input_event::TimedInputEvent;

pub(crate) type RawEvent = (u16, u16, i32);

pub(crate) fn key_event(key: KeyCode, value: i32) -> RawEvent {
    (EventType::KEY.0, key.0, value)
}

pub(crate) fn absolute_event(axis: AbsoluteAxisCode, value: i32) -> RawEvent {
    (EventType::ABSOLUTE.0, axis.0, value)
}

pub(crate) fn is_report(event: &TimedInputEvent) -> bool {
    event.event_type == EventType::SYNCHRONIZATION.0
        && event.code == SynchronizationCode::SYN_REPORT.0
}

pub(crate) fn frame(
    offset_microseconds: u64,
    events: impl IntoIterator<Item = RawEvent>,
) -> Vec<TimedInputEvent> {
    let report = (
        EventType::SYNCHRONIZATION.0,
        SynchronizationCode::SYN_REPORT.0,
        0,
    );
    events
        .into_iter()
        .chain(once(report))
        .map(|(event_type, code, value)| {
            TimedInputEvent::builder()
                .offset_microseconds(offset_microseconds)
                .event_type(event_type)
                .code(code)
                .value(value)
                .build()
        })
        .collect()
}
