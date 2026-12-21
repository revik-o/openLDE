use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestClientError, TestWindow, WindowRequest,
};
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

use crate::client_support::exchange_with_compositor;
use crate::screens_support::start_with_outputs;
use crate::temporary_compositor::TemporaryCompositor;

pub const SCREEN_WIDTH: i32 = 1280;
pub const LEFT_SCREEN: u64 = 1;
pub const RIGHT_SCREEN: u64 = 2;
const LEFT_BUTTON: u32 = 0x110;
const GRIP: (i32, i32) = (20, 14);

fn screen(identifier: u64, name: &str, refresh_millihertz: u32) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(name)
        .pixel_width(SCREEN_WIDTH.unsigned_abs())
        .pixel_height(720)
        .refresh_millihertz(refresh_millihertz)
        .scale(1.0)
        .build()
}

pub fn start_two_screens(name: &str) -> Result<TemporaryCompositor, CompositorError> {
    let screens = vec![
        screen(LEFT_SCREEN, "LEFT-1", 60_000),
        screen(RIGHT_SCREEN, "RIGHT-1", 144_000),
    ];
    start_with_outputs(name, screens)
}

pub fn open_window(client: &mut TestClient, title: &str) -> Result<TestWindow, TestClientError> {
    open_sized_window(client, title, (200, 100))
}

pub fn open_sized_window(
    client: &mut TestClient,
    title: &str,
    (width, height): (u32, u32),
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Screens")
        .width(width)
        .height(height)
        .colour(Colour::opaque(40, 80, 120))
        .opaque_buffer(true)
        .decoration(DecorationPreference::ServerSide)
        .build();
    client.open_window(&request)
}

pub fn frame_of(running: &RunningCompositor, title: &str) -> Result<Rectangle, CompositorError> {
    running
        .window_frame(title)?
        .ok_or(CompositorError::Unavailable)
}

pub fn drag_frame_to(
    running: &RunningCompositor,
    title: &str,
    (left, top): (i32, i32),
) -> Result<(), CompositorError> {
    let frame = frame_of(running, title)?;
    let (x, y) = (frame.x + GRIP.0, frame.y + GRIP.1);
    running.move_pointer_to(f64::from(x), f64::from(y))?;
    running.press_pointer_button(LEFT_BUTTON)?;
    running.move_pointer_to(f64::from(left + GRIP.0), f64::from(top + GRIP.1))?;
    running.release_pointer_button(LEFT_BUTTON)
}

pub fn present(
    running: &RunningCompositor,
    client: &mut TestClient,
    identifier: u64,
) -> Result<(), CompositorError> {
    running.present_output(OutputIdentifier::new(identifier))?;
    exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)
}
