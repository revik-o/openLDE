use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{Colour, NestedSession, TestClient, WindowRequest};
use openlde_session::{LevelFilter, Logging, MemoryUsage, PerformanceProbe};
use tempfile::tempdir;
use tracing::subscriber::with_default;

mod log_support;
mod runtime_directory_support;
mod session_log_support;

use log_support::wait_for_log;
use runtime_directory_support::temporary_runtime_directory;
use session_log_support::session_log_text;

const HOST_SOCKET: &str = "host";
const HOST_FRAMES: u32 = 30;
const HOST_FRAME_INTERVAL: Duration = Duration::from_millis(16);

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

fn present_host_frames(host: &RunningCompositor) -> Result<(), CompositorError> {
    (0..HOST_FRAMES).try_for_each(|_| {
        host.render_frame()?;
        sleep(HOST_FRAME_INTERVAL);
        Ok(())
    })
}

#[test]
fn a_nested_session_logs_time_to_first_frame_and_frame_times() {
    let runtime_directory = temporary_runtime_directory().expect("a runtime directory");
    let host = Compositor::builder()
        .runtime_directory(runtime_directory.path().to_path_buf())
        .socket_name(HOST_SOCKET)
        .build()
        .start_headless()
        .expect("the headless host starts");
    let mut session = NestedSession::builder()
        .binary(env!("CARGO_BIN_EXE_openlde"))
        .host_socket(runtime_directory.path().join(HOST_SOCKET))
        .runtime_directory(runtime_directory.path())
        .build()
        .start()
        .expect("the nested session starts");
    let socket_path = runtime_directory.path().join(session.socket_name());
    let mut client = TestClient::connect(&socket_path).expect("a client connects");
    let request = WindowRequest::builder()
        .title("Probed")
        .application_identifier("openlde.probe")
        .width(200)
        .height(100)
        .colour(Colour::opaque(40, 90, 160))
        .build();
    client.open_window(&request).expect("the window opens");

    let presented = present_host_frames(&host);
    let status = session.terminate().expect("the session exits");

    let contents = session_log_text(&runtime_directory.path().join("state"));
    assert!(
        presented.is_ok(),
        "the host must render frames: {presented:?}"
    );
    assert_eq!(status.code(), Some(0), "the session must exit cleanly");
    assert!(
        contents.contains("time to first frame") && contents.contains("first_frame_milliseconds="),
        "a nested session that presented frames must log the time to its first frame; got: {contents:?}"
    );
    assert!(
        contents.contains("frame times") && contents.contains("median_milliseconds="),
        "a nested session that presented frames must log its frame time percentiles; got: {contents:?}"
    );
}
