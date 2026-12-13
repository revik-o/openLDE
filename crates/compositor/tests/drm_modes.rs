use openlde_compositor::{ConnectorMode, FrameFailures, modes_in_order};

const FAILURE_LIMIT: usize = 100;

fn mode(size: (u32, u32), refresh_millihertz: u32, preferred: bool) -> ConnectorMode {
    ConnectorMode::builder()
        .width(size.0)
        .height(size.1)
        .refresh_millihertz(refresh_millihertz)
        .preferred(preferred)
        .build()
}

fn retries_before_giving_up(failures: &mut FrameFailures) -> usize {
    (0..FAILURE_LIMIT).take_while(|_| failures.failed()).count()
}

#[test]
fn failed_frame_is_retried_before_giving_up() {
    let retries = retries_before_giving_up(&mut FrameFailures::default());
    assert!(
        retries >= 1,
        "one failed frame must schedule another frame, not stop the backend"
    );
    assert!(
        retries < FAILURE_LIMIT,
        "repeated failed frames must stop the backend"
    );

    let mut recovered = FrameFailures::default();
    recovered.failed();
    recovered.succeeded();
    assert_eq!(
        retries_before_giving_up(&mut recovered),
        retries,
        "a frame that succeeds must clear the earlier failures"
    );
}

#[test]
fn largest_mode_is_chosen_over_the_preferred_flag() {
    let flagged = mode((1280, 800), 60_000, true);
    let largest = mode((3840, 2160), 60_000, false);
    let faster = mode((1920, 1080), 144_000, false);
    assert_eq!(
        modes_in_order(&[flagged, largest, faster]),
        [largest, faster, flagged]
    );

    let largest_without_flag = mode((2560, 1440), 60_000, false);
    let smallest = mode((1280, 720), 60_000, false);
    assert_eq!(
        modes_in_order(&[faster, largest_without_flag, smallest]),
        [largest_without_flag, faster, smallest]
    );
}

#[test]
fn fastest_refresh_wins_at_the_largest_resolution() {
    let flagged_slowest = mode((1920, 1080), 60_000, true);
    let fastest = mode((1920, 1080), 144_000, false);
    let middle = mode((1920, 1080), 120_000, false);
    assert_eq!(
        modes_in_order(&[flagged_slowest, fastest, middle]),
        [fastest, middle, flagged_slowest]
    );
}

#[test]
fn preferred_flag_breaks_a_tie_of_size_and_refresh() {
    let plain = mode((1920, 1080), 60_000, false);
    let flagged = mode((1920, 1080), 60_000, true);
    assert_eq!(modes_in_order(&[plain, flagged]), [flagged, plain]);
}

#[test]
fn no_modes_give_1280_by_720() {
    let fallback: Vec<(u32, u32, u32)> = modes_in_order(&[])
        .iter()
        .map(|mode| (mode.width, mode.height, mode.refresh_millihertz))
        .collect();
    assert_eq!(fallback, [(1280, 720, 60_000)]);
}
