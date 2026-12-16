use std::error::Error;
use std::time::{Duration, Instant};

use openlde_session::{LevelFilter, Logging, MemoryUsage, PerformanceProbe};
use tempfile::tempdir;
use tracing::subscriber::with_default;

mod log_support;

use log_support::wait_for_log;

const FAST_FRAMES: u32 = 180;
const SLOW_FRAMES: u32 = 15;
const STALLS: u32 = 5;

fn reported_log(report: impl FnOnce(), marker: &str) -> Result<String, Box<dyn Error>> {
    let directory = tempdir()?;
    let logging = Logging::builder()
        .state_directory(directory.path().to_path_buf())
        .level_filter(LevelFilter::from_text("info"))
        .build();
    let subscriber = logging.subscriber()?;
    with_default(subscriber, report);
    Ok(wait_for_log(logging.log_file_path(), marker))
}

fn presented_frames(probe: &mut PerformanceProbe, start: Instant, gaps: &[(u32, u64)]) {
    let mut now = start;
    probe.frame_presented(now);
    gaps.iter().for_each(|(count, milliseconds)| {
        (0..*count).for_each(|_| {
            now += Duration::from_millis(*milliseconds);
            probe.frame_presented(now);
        });
    });
}

#[test]
fn first_frame_time_is_recorded() -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    let mut probe = PerformanceProbe::started_at(started);
    assert_eq!(probe.time_to_first_frame(), None);

    probe.frame_presented(started + Duration::from_millis(250));
    probe.frame_presented(started + Duration::from_millis(266));

    assert_eq!(
        probe.time_to_first_frame(),
        Some(Duration::from_millis(250))
    );
    let contents = reported_log(|| probe.report(), "peak_kibibytes")?;
    assert!(
        contents.contains("time to first frame")
            && contents.contains("first_frame_milliseconds=250.00"),
        "the report should carry the time to the first frame; got: {contents:?}"
    );
    assert!(
        contents.contains("memory use") && contents.contains("resident_kibibytes="),
        "the report should carry the memory use; got: {contents:?}"
    );
    Ok(())
}

#[test]
fn frame_time_percentiles_are_reported() -> Result<(), Box<dyn Error>> {
    let started = Instant::now();
    let mut probe = PerformanceProbe::started_at(started);
    assert_eq!(probe.frame_time_percentiles(), None);

    presented_frames(
        &mut probe,
        started,
        &[(FAST_FRAMES, 16), (SLOW_FRAMES, 20), (STALLS, 100)],
    );

    let percentiles = probe
        .frame_time_percentiles()
        .expect("two hundred frame times were recorded");
    assert_eq!(percentiles.median(), Duration::from_millis(16));
    assert_eq!(percentiles.ninety_fifth(), Duration::from_millis(20));
    assert_eq!(percentiles.ninety_ninth(), Duration::from_millis(100));
    assert_eq!(percentiles.longest(), Duration::from_millis(100));
    let contents = reported_log(|| probe.report(), "peak_kibibytes")?;
    assert!(
        contents.contains("frame times")
            && contents.contains("median_milliseconds=16.00")
            && contents.contains("ninety_fifth_milliseconds=20.00")
            && contents.contains("ninety_ninth_milliseconds=100.00")
            && contents.contains("longest_milliseconds=100.00"),
        "the report should carry the percentiles; got: {contents:?}"
    );
    Ok(())
}

#[test]
fn memory_use_is_read_from_the_process_status() {
    let status = "Name:\topenlde\nVmHWM:\t   40960 kB\nVmRSS:\t   30720 kB\nThreads:\t4\n";

    let usage = MemoryUsage::from_status(status).expect("both lines are present");

    assert_eq!(usage.resident_kibibytes(), 30720);
    assert_eq!(usage.peak_kibibytes(), 40960);
    assert_eq!(MemoryUsage::from_status("Name:\topenlde\n"), None);
}
