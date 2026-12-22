use std::collections::{BTreeMap, BTreeSet};

use openlde_end_to_end_testing::{InputScript, InputScriptError, Step, TimedInputEvent};

const EVENT_TYPE_SYNCHRONIZE: u16 = 0;
const EVENT_TYPE_KEY: u16 = 1;
const EVENT_TYPE_ABSOLUTE: u16 = 3;
const SYN_REPORT: u16 = 0;
const ABS_MT_SLOT: u16 = 0x2f;
const ABS_MT_POSITION_X: u16 = 0x35;
const ABS_MT_POSITION_Y: u16 = 0x36;
const ABS_MT_TRACKING_ID: u16 = 0x39;
const BUTTON_TOUCH: u16 = 0x14a;
const BUTTON_TOOL_TRIPLETAP: u16 = 0x14e;
const KEY_ENTER: u16 = 28;
const KEY_S: u16 = 31;
const KEY_L: u16 = 38;
const FRAME_INTERVAL_MICROSECONDS: u64 = 10_000;
const SWIPE_DURATION_MICROSECONDS: u64 = 200_000;
const EXPECTED_DISPLACEMENT_UNITS: i32 = -488;

type EventTuple = (u16, u16, i32);

fn swipe(release: bool) -> Step {
    Step::TouchpadSwipe {
        fingers: 3,
        delta_x: -480.0,
        delta_y: 0.0,
        duration_milliseconds: 200,
        release,
    }
}

fn events_of(step: &Step) -> Result<Vec<TimedInputEvent>, InputScriptError> {
    InputScript::from_step(step).map(|script| script.events)
}

fn tuple(event: &TimedInputEvent) -> EventTuple {
    (event.event_type, event.code, event.value)
}

fn is_report(event: &TimedInputEvent) -> bool {
    event.event_type == EVENT_TYPE_SYNCHRONIZE && event.code == SYN_REPORT
}

fn frames(events: &[TimedInputEvent]) -> Vec<&[TimedInputEvent]> {
    events.split_inclusive(is_report).collect()
}

fn frame_offset(frame: &[TimedInputEvent]) -> u64 {
    frame.first().map_or(0, |event| event.offset_microseconds)
}

fn count(frame: &[TimedInputEvent], code: u16) -> usize {
    frame
        .iter()
        .filter(|event| event.event_type == EVENT_TYPE_ABSOLUTE && event.code == code)
        .count()
}

fn contains(frame: &[TimedInputEvent], wanted: EventTuple) -> bool {
    frame.iter().any(|event| tuple(event) == wanted)
}

fn absolute_values(frame: &[TimedInputEvent], code: u16) -> Vec<i32> {
    frame
        .iter()
        .filter(|event| event.event_type == EVENT_TYPE_ABSOLUTE && event.code == code)
        .map(|event| event.value)
        .collect()
}

fn positions_by_slot(events: &[TimedInputEvent]) -> BTreeMap<i32, Vec<i32>> {
    let start = (0_i32, BTreeMap::<i32, Vec<i32>>::new());
    events
        .iter()
        .fold(start, |(slot, mut positions), event| {
            match (event.event_type, event.code) {
                (EVENT_TYPE_ABSOLUTE, ABS_MT_SLOT) => (event.value, positions),
                (EVENT_TYPE_ABSOLUTE, ABS_MT_POSITION_X) => {
                    positions.entry(slot).or_default().push(event.value);
                    (slot, positions)
                }
                _ => (slot, positions),
            }
        })
        .1
}

fn displacements(events: &[TimedInputEvent]) -> Vec<i32> {
    positions_by_slot(events)
        .values()
        .map(|values| {
            let first = values.first().copied().unwrap_or(0);
            values.last().copied().unwrap_or(0) - first
        })
        .collect()
}

fn press_and_release(code: u16) -> Vec<EventTuple> {
    vec![
        (EVENT_TYPE_KEY, code, 1),
        (EVENT_TYPE_SYNCHRONIZE, SYN_REPORT, 0),
        (EVENT_TYPE_KEY, code, 0),
        (EVENT_TYPE_SYNCHRONIZE, SYN_REPORT, 0),
    ]
}

fn strictly_increasing(offsets: &[u64]) -> bool {
    offsets
        .iter()
        .zip(offsets.iter().skip(1))
        .all(|(earlier, later)| earlier < later)
}

fn assert_frame_timing(all_frames: &[&[TimedInputEvent]]) {
    assert_eq!(all_frames.len(), 21, "one landing and twenty motion frames");
    assert!(
        all_frames
            .iter()
            .all(|frame| frame.last().is_some_and(is_report))
    );
    assert!(all_frames.iter().all(|frame| {
        let offset = frame_offset(frame);
        frame
            .iter()
            .all(|event| event.offset_microseconds == offset)
    }));
    let offsets: Vec<u64> = all_frames.iter().map(|frame| frame_offset(frame)).collect();
    assert!(strictly_increasing(&offsets));
    let motion: Vec<u64> = (1..=20)
        .map(|index| index * FRAME_INTERVAL_MICROSECONDS)
        .collect();
    assert_eq!(offsets.get(1..), Some(motion.as_slice()));
    assert_eq!(offsets.last(), Some(&SWIPE_DURATION_MICROSECONDS));
}

fn assert_landing(landing: &[TimedInputEvent]) {
    let identifiers = absolute_values(landing, ABS_MT_TRACKING_ID);
    assert_eq!(identifiers.iter().collect::<BTreeSet<_>>().len(), 3);
    assert!(identifiers.iter().all(|identifier| *identifier >= 0));
    let slots: BTreeSet<i32> = absolute_values(landing, ABS_MT_SLOT).into_iter().collect();
    assert_eq!(slots, BTreeSet::from([0, 1, 2]));
    assert_eq!(count(landing, ABS_MT_POSITION_X), 3);
    assert_eq!(count(landing, ABS_MT_POSITION_Y), 3);
    assert!(contains(landing, (EVENT_TYPE_KEY, BUTTON_TOUCH, 1)));
    assert!(contains(
        landing,
        (EVENT_TYPE_KEY, BUTTON_TOOL_TRIPLETAP, 1)
    ));
}

#[test]
fn swipe_step_becomes_a_timed_event_sequence() {
    let events = events_of(&swipe(false)).unwrap();
    let all_frames = frames(&events);
    assert_frame_timing(&all_frames);
    assert_landing(all_frames.first().copied().unwrap());
}

#[test]
fn swipe_moves_every_finger_by_the_converted_distance() {
    let events = events_of(&swipe(false)).unwrap();
    let moved = displacements(&events);
    assert_eq!(moved.len(), 3, "three fingers report positions");
    assert!(
        moved
            .iter()
            .all(|distance| (distance - EXPECTED_DISPLACEMENT_UNITS).abs() <= 1),
        "displacements {moved:?} should be {EXPECTED_DISPLACEMENT_UNITS} within 1"
    );
}

#[test]
fn swipe_without_release_keeps_every_finger_down() {
    let events = events_of(&swipe(false)).unwrap();
    assert!(!events.is_empty(), "the swipe produces events");
    assert!(!absolute_values(&events, ABS_MT_TRACKING_ID).contains(&-1));
    assert!(!contains(
        &events,
        (EVENT_TYPE_KEY, BUTTON_TOOL_TRIPLETAP, 0)
    ));
    assert!(!contains(&events, (EVENT_TYPE_KEY, BUTTON_TOUCH, 0)));
}

#[test]
fn released_swipe_lifts_every_finger_in_one_last_frame() {
    let held = events_of(&swipe(false)).unwrap();
    let released = events_of(&swipe(true)).unwrap();
    let held_frames = frames(&held);
    let released_frames = frames(&released);
    assert_eq!(released_frames.len(), held_frames.len() + 1);
    assert_eq!(
        released_frames.get(..held_frames.len()),
        Some(held_frames.as_slice())
    );
    let lift = released_frames.last().copied().unwrap();
    assert!(frame_offset(lift) >= SWIPE_DURATION_MICROSECONDS);
    assert_eq!(absolute_values(lift, ABS_MT_TRACKING_ID), vec![-1, -1, -1]);
    assert!(contains(lift, (EVENT_TYPE_KEY, BUTTON_TOUCH, 0)));
    assert!(contains(lift, (EVENT_TYPE_KEY, BUTTON_TOOL_TRIPLETAP, 0)));
    assert!(lift.last().is_some_and(is_report));
}

#[test]
fn typed_text_becomes_key_events() {
    let step = Step::TypeText {
        text: "ls\n".to_owned(),
    };
    let events = events_of(&step).unwrap();
    let expected: Vec<EventTuple> = [KEY_L, KEY_S, KEY_ENTER]
        .into_iter()
        .flat_map(press_and_release)
        .collect();
    let actual: Vec<EventTuple> = events.iter().map(tuple).collect();
    assert_eq!(actual, expected);
    let offsets: Vec<u64> = events
        .iter()
        .map(|event| event.offset_microseconds)
        .collect();
    assert!(offsets.is_sorted(), "offsets {offsets:?} never decrease");
}

fn swipe_by(delta_x: f64, delta_y: f64) -> Step {
    Step::TouchpadSwipe {
        fingers: 3,
        delta_x,
        delta_y,
        duration_milliseconds: 200,
        release: true,
    }
}

fn leaves_touchpad(step: &Step) -> bool {
    matches!(
        InputScript::from_step(step).err(),
        Some(InputScriptError::SwipeLeavesTouchpad { fingers: 3, .. })
    )
}

#[test]
fn swipe_past_the_touchpad_edge_is_refused() {
    assert!(
        leaves_touchpad(&swipe_by(2000.0, 0.0)),
        "a 51 millimetre sideways swipe must be refused"
    );
    assert!(
        InputScript::from_step(&swipe_by(-480.0, 0.0)).is_ok(),
        "a 12 millimetre sideways swipe must be accepted"
    );
    assert!(
        leaves_touchpad(&swipe_by(0.0, 1500.0)),
        "a 38 millimetre downward swipe must be refused"
    );
}
