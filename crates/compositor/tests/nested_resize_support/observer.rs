use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use openlde_end_to_end_testing::{Colour, OutputDescription, TestClient, WindowRequest};

const POLL_INTERVAL: Duration = Duration::from_millis(50);
pub const WINDOW_WIDTH: u32 = 400;
pub const WINDOW_HEIGHT: u32 = 300;

fn window_request() -> WindowRequest {
    WindowRequest::builder()
        .title("Probe")
        .application_identifier("org.openlde.Probe")
        .width(WINDOW_WIDTH)
        .height(WINDOW_HEIGHT)
        .colour(Colour::opaque(0, 255, 0))
        .build()
}

pub fn observe(socket_path: &Path, with_window: bool) -> Result<(), String> {
    let described = |error| format!("nested client failed: {error:?}");
    let mut client = TestClient::connect(socket_path).map_err(described)?;
    let _window = with_window
        .then(|| client.open_window(&window_request()))
        .transpose()
        .map_err(described)?;
    let mut announced = None;
    loop {
        client.dispatch_pending().map_err(described)?;
        let mode = client
            .outputs()
            .map_err(described)?
            .first()
            .map(OutputDescription::mode);
        if mode != announced {
            announced = mode;
            mode.into_iter()
                .for_each(|(width, height, _)| println!("output {width} {height}"));
        }
        sleep(POLL_INTERVAL);
    }
}
