use std::fs::read_to_string;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_session::{LevelFilter, Logging};
use tempfile::tempdir;
use tracing::{debug, info, subscriber::with_default};

fn wait_for_log(path: &Path, marker: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let contents = read_to_string(path).unwrap_or_default();
        if contents.contains(marker) || Instant::now() >= deadline {
            return contents;
        }
        sleep(Duration::from_millis(10));
    }
}

fn emit_debug_event() {
    debug!("debug-filter-marker");
}

fn emit_information_event() {
    info!("info-filter-marker");
}

fn emit_filter_events() {
    emit_debug_event();
    emit_information_event();
}

#[test]
fn log_file_is_created_in_the_state_directory() {
    let directory = tempdir().expect("temporary state directory should be created");
    let logging = Logging::builder()
        .state_directory(directory.path().to_path_buf())
        .level_filter(LevelFilter::from_text("info"))
        .build();
    let subscriber = logging.subscriber().expect("subscriber should be created");
    with_default(subscriber, || info!("session-start-marker"));
    let path = logging.log_file_path();
    assert!(
        path.starts_with(directory.path()),
        "log file should be under the state directory"
    );
    let contents = wait_for_log(path, "session-start-marker");
    assert!(
        contents.contains("session-start-marker"),
        "session event should be written to the log file; got: {contents:?}"
    );
}

#[test]
fn log_level_follows_the_environment() {
    let directory = tempdir().expect("temporary state directory should be created");
    for filter in ["info", "debug"] {
        let logging = Logging::builder()
            .state_directory(directory.path().join(filter))
            .level_filter(LevelFilter::from_text(filter))
            .build();
        let subscriber = logging.subscriber().expect("subscriber should be created");
        with_default(subscriber, emit_filter_events);
        let contents = wait_for_log(logging.log_file_path(), "info-filter-marker");
        assert!(
            contents.contains("info-filter-marker"),
            "info event should be written for {filter}; got: {contents:?}"
        );
        assert_eq!(
            contents.contains("debug-filter-marker"),
            filter == "debug",
            "debug event should follow the {filter} filter; got: {contents:?}"
        );
    }
}
