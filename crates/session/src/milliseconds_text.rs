use std::time::Duration;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

pub(crate) fn milliseconds_text(duration: Duration) -> String {
    format!("{:.2}", duration.as_secs_f64() * MILLISECONDS_PER_SECOND)
}
