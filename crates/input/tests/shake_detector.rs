use std::hint::black_box;
use std::time::{Duration, Instant};

use openlde_input::{PointerMotion, ShakeDetector};
use proptest::collection::vec as motions_of;
use proptest::prelude::{prop_assert, proptest};

const TOLERANCE: f64 = 1e-9;
const STROKE_DISTANCE: f64 = 100.0;
const STEP_COUNT: u64 = 10;
const STEP_DIVISOR: f64 = 10.0;
const BENCHMARK_EVENTS: u32 = 10_000;
const BENCHMARK_RUNS: usize = 1000;

fn motion(delta_x: f64, delta_y: f64, milliseconds: u64) -> PointerMotion {
    PointerMotion::builder()
        .delta_x(delta_x)
        .delta_y(delta_y)
        .time(Duration::from_millis(milliseconds))
        .build()
}

fn stroke(
    detector: &mut ShakeDetector,
    direction: f64,
    (start_milliseconds, stroke_milliseconds): (u64, u64),
) -> f64 {
    let step_milliseconds = stroke_milliseconds / STEP_COUNT;
    let step_distance = direction * STROKE_DISTANCE / STEP_DIVISOR;
    (1..=STEP_COUNT)
        .map(|step| {
            detector.record(motion(
                step_distance,
                0.0,
                start_milliseconds + step * step_milliseconds,
            ))
        })
        .last()
        .unwrap_or(1.0)
}

fn shake(detector: &mut ShakeDetector, stroke_count: u64, stroke_milliseconds: u64) -> (f64, u64) {
    let mut size = 1.0;
    let mut now = 0;
    (0..stroke_count).for_each(|index| {
        let direction = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
        size = stroke(detector, direction, (now, stroke_milliseconds));
        now += stroke_milliseconds;
    });
    (size, now)
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn steady_fast_motion_in_one_direction_is_not_a_shake() {
    let mut detector = ShakeDetector::default();
    let sizes = (1..=200)
        .map(|step| detector.record(motion(20.0, 0.0, step * 5)))
        .collect::<Vec<_>>();

    assert!(
        sizes.iter().all(|size| (size - 1.0).abs() < TOLERANCE),
        "motion in one direction must keep the normal size"
    );
}

#[test]
fn slow_back_and_forth_motion_is_not_a_shake() {
    let mut detector = ShakeDetector::default();
    let (size, _) = shake(&mut detector, 12, 400);

    assert_close(size, 1.0);
}

#[test]
fn four_fast_reversals_within_800_ms_start_a_shake() {
    let mut detector = ShakeDetector::default();
    let (size_before, _) = shake(&mut detector, 4, 50);
    let (size_after, _) = shake(&mut ShakeDetector::default(), 5, 50);

    assert_close(size_before, 1.0);
    assert_close(size_after, 2.0);
}

#[test]
fn longer_shaking_grows_the_size_up_to_four_times() {
    let sizes = [6_u64, 7, 9, 12, 20]
        .into_iter()
        .map(|strokes| shake(&mut ShakeDetector::default(), strokes, 50).0)
        .collect::<Vec<_>>();

    let expected = [2.5, 3.0, 4.0, 4.0, 4.0];
    sizes
        .iter()
        .zip(expected)
        .for_each(|(size, wanted)| assert_close(*size, wanted));
}

#[test]
fn the_size_returns_to_normal_after_shaking_stops() {
    let mut detector = ShakeDetector::default();
    let (size, now) = shake(&mut detector, 8, 50);
    let just_before_end = detector.target_size(Duration::from_millis(now + 200));
    let after_end = detector.target_size(Duration::from_millis(now + 260));
    let next_motion = detector.record(motion(5.0, 0.0, now + 600));

    assert_close(size, 3.5);
    assert_close(just_before_end, 3.5);
    assert_close(after_end, 1.0);
    assert_close(next_motion, 1.0);
}

proptest! {
    #[test]
    fn size_stays_between_one_and_four_for_any_motion(
        events in motions_of((-3000.0_f64..3000.0, -3000.0_f64..3000.0, 0_u64..400), 0..300)
    ) {
        let mut detector = ShakeDetector::default();
        let mut now = 0_u64;
        for (delta_x, delta_y, step) in events {
            now += step;
            let size = detector.record(motion(delta_x, delta_y, now));
            prop_assert!((1.0..=4.0).contains(&size));
            let later = detector.target_size(Duration::from_millis(now + step));
            prop_assert!((1.0..=4.0).contains(&later));
        }
    }
}

#[test]
fn one_motion_event_takes_under_a_microsecond() {
    let events = (0..u64::from(BENCHMARK_EVENTS))
        .map(|index| {
            let direction = if (index / 5).is_multiple_of(2) {
                12.0
            } else {
                -12.0
            };
            motion(direction, 1.0, index)
        })
        .collect::<Vec<_>>();
    let fastest = (0..BENCHMARK_RUNS)
        .map(|_| {
            let mut detector = ShakeDetector::default();
            let started = Instant::now();
            events.iter().for_each(|event| {
                black_box(detector.record(black_box(*event)));
            });
            started.elapsed()
        })
        .min()
        .unwrap_or(Duration::MAX);

    let per_event = fastest.as_secs_f64() / f64::from(BENCHMARK_EVENTS);
    assert!(
        per_event < 1e-6,
        "one motion event took {} ns, the budget is 1000 ns",
        per_event * 1e9
    );
}
