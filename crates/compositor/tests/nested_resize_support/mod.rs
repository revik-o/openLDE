mod frame_probe;
mod hosted_run;
mod observer;
mod selection;
mod waiting;

pub use frame_probe::window_pixel_count;
pub use hosted_run::{HOSTED_SCENARIO, HostedRun, with_hosted};
pub use observer::{WINDOW_HEIGHT, WINDOW_WIDTH, observe};
pub use selection::selected;
pub use waiting::{exit_after, wait_for};
