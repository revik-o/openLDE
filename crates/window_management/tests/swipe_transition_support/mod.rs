use std::time::Duration;

use openlde_window_management::SwipeTransition;

pub fn moment(milliseconds: u32) -> Duration {
    Duration::from_millis(u64::from(milliseconds))
}

pub fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

pub fn dragged(events: &[(u32, f64)]) -> SwipeTransition {
    let mut transition = SwipeTransition::default();
    transition.begin(moment(0));
    events
        .iter()
        .for_each(|(time, share)| transition.travel(*share, moment(*time)));
    transition
}

pub fn steady_events(count: u32, interval: u32, share: f64) -> Vec<(u32, f64)> {
    (1..=count).map(|step| (step * interval, share)).collect()
}

pub fn samples_of(
    transition: &SwipeTransition,
    (start, end, interval): (u32, u32, usize),
) -> Vec<f64> {
    (start..=end)
        .step_by(interval)
        .map(|time| transition.shown(moment(time)))
        .collect()
}
