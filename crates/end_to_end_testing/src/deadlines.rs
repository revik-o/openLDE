use std::time::Duration;

pub const EXIT_DEADLINE: Duration = Duration::from_secs(4);
pub const OPEN_WINDOW_DEADLINE: Duration = Duration::from_secs(4);
pub(crate) const COMMIT_DEADLINE: Duration = OPEN_WINDOW_DEADLINE;
pub(crate) const OPEN_POPUP_DEADLINE: Duration = OPEN_WINDOW_DEADLINE;
pub(crate) const RELEASE_DEADLINE: Duration = OPEN_WINDOW_DEADLINE;
pub(crate) const STANDARD_ERROR_DEADLINE: Duration = Duration::from_millis(250);
pub(crate) const OUTPUT_CAPTURE_DEADLINE: Duration = Duration::from_secs(8);
