use std::iter::repeat_with;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};
use openlde_window_management::Rectangle;

const EVENT_TIMEOUT: Duration = Duration::from_secs(2);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub fn open_coloured_window(
    client: &mut TestClient,
    (title, [red, green, blue]): (&str, [u8; 3]),
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Focused")
        .width(200)
        .height(100)
        .colour(Colour::opaque(red, green, blue))
        .build();
    client.open_window(&request)
}

pub fn geometry_of(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    let record = running
        .window_list_snapshot()
        .ok()?
        .into_iter()
        .find(|record| record.title == title)?;
    running.window_geometry(record.identifier).ok()?
}

pub fn dispatch_while(
    client: &mut TestClient,
    waiting: impl Fn() -> bool,
) -> Result<(), TestClientError> {
    let deadline = Instant::now() + EVENT_TIMEOUT;
    repeat_with(|| waiting() && Instant::now() < deadline)
        .take_while(|&keep_going| keep_going)
        .try_for_each(|_| {
            sleep(POLL_INTERVAL);
            client.dispatch_pending()
        })?;
    client.dispatch_pending()
}
