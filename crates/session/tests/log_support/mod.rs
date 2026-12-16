use std::fs::read_to_string;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub fn wait_for_log(path: &Path, marker: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let contents = read_to_string(path).unwrap_or_default();
        if contents.contains(marker) || Instant::now() >= deadline {
            return contents;
        }
        sleep(Duration::from_millis(10));
    }
}
