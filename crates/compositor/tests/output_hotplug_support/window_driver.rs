use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{Colour, TestClient, TestWindow, WindowRequest};
use openlde_window_management::Rectangle;

const LEFT_BUTTON: u32 = 0x110;
const GRIP_INSET: i32 = 10;
pub const WIDE_SIZE: (u32, u32) = (400, 180);
pub const STRANDED: [TitledOrigin; 2] = [("Right", (800, 50)), ("Below", (100, 560))];

type TitledOrigin = (&'static str, (i32, i32));

pub fn open_window(
    client: &mut TestClient,
    (title, (width, height)): (&str, (u32, u32)),
) -> Option<TestWindow> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Hotplug")
        .width(width)
        .height(height)
        .colour(Colour::opaque(90, 60, 30))
        .build();
    client.open_window(&request).ok()
}

pub fn settle(client: &mut TestClient) -> Option<()> {
    client.global_interfaces().ok()?;
    client.dispatch_pending().ok()?;
    client.global_interfaces().ok().map(drop)
}

fn request_move_at(
    running: &RunningCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    (x, y): (f64, f64),
) -> Option<()> {
    running.move_pointer_to(x, y).ok()?;
    running.press_pointer_button(LEFT_BUTTON).ok()?;
    settle(client)?;
    client
        .request_move(window, client.latest_press_serial())
        .ok()
}

fn release_at(
    running: &RunningCompositor,
    client: &mut TestClient,
    (x, y): (f64, f64),
) -> Option<()> {
    running.move_pointer_to(x, y).ok()?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    settle(client)
}

pub fn start_drag(
    running: &RunningCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    title: &str,
) -> Option<(f64, f64)> {
    let frame = running.window_frame(title).ok()??;
    let grip = (
        f64::from(frame.x + frame.width / 2),
        f64::from(frame.y + frame.height / 2),
    );
    request_move_at(running, (client, window), grip)?;
    Some(grip)
}

pub fn drag_right(
    running: &RunningCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    (title, distance): (&str, i32),
) -> Option<()> {
    let (x, y) = start_drag(running, (client, window), title)?;
    release_at(running, client, (x + f64::from(distance), y))
}

pub fn drag_to(
    running: &RunningCompositor,
    (client, window): (&mut TestClient, &TestWindow),
    (title, (left, top)): (&str, (i32, i32)),
) -> Option<Rectangle> {
    let frame = running.window_frame(title).ok()??;
    let grip = (frame.width - GRIP_INSET, frame.height / 2);
    let gripped = |x: i32, y: i32| (f64::from(x + grip.0), f64::from(y + grip.1));
    request_move_at(running, (client, window), gripped(frame.x, frame.y))?;
    release_at(running, client, gripped(left, top))?;
    running.window_frame(title).ok()?
}

pub fn lies_inside(frame: Rectangle, (width, height): (i32, i32)) -> bool {
    frame.x >= 0
        && frame.y >= 0
        && frame.x + frame.width <= width
        && frame.y + frame.height <= height
}

pub fn strand_windows(
    running: &RunningCompositor,
    client: &mut TestClient,
) -> Option<Vec<TestWindow>> {
    STRANDED
        .into_iter()
        .map(|(title, origin)| {
            let window = open_window(client, (title, WIDE_SIZE))?;
            let dragged = drag_to(running, (&mut *client, &window), (title, origin))?;
            ((dragged.x, dragged.y) == origin).then_some(window)
        })
        .collect()
}
