use std::fmt::Debug;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, CursorBadge, CursorImage, OPEN_WINDOW_DEADLINE, PointerEvent, TestClient, TestWindow,
    WindowRequest,
};
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

use crate::screens_support::start_with_outputs;
use crate::temporary_compositor::TemporaryCompositor;

pub const RESTING_POINT: (f64, f64) = (1290.0, 100.0);
const LEFT_BUTTON: u32 = 0x110;
const GRAB_OFFSET: (i32, i32) = (10, 80);
const WINDOW_SIZE: (u32, u32) = (300, 200);
const BADGED_ROOT_EDGE: u32 = 16;
const BADGED_ROOT_HOTSPOT: (i32, i32) = (30, 0);
const BADGE_SIZE: (u32, u32) = (8, 8);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub type TestResult<Value> = Result<Value, String>;
type CursorOverWindow = (TemporaryCompositor, TestClient, TestWindow);

fn described<Value>(result: Result<Value, impl Debug>) -> TestResult<Value> {
    result.map_err(|error| format!("{error:?}"))
}

pub fn output(
    identifier: u64,
    name: &str,
    (width, height, scale): (u32, u32, f64),
) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(name)
        .pixel_width(width)
        .pixel_height(height)
        .scale(scale)
        .build()
}

fn wait_until(client: &mut TestClient, done: impl Fn(&TestClient) -> bool) -> TestResult<()> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    while !done(client) {
        if Instant::now() >= deadline {
            return Err("the client did not receive the expected pointer events".to_owned());
        }
        described(client.dispatch_pending())?;
        sleep(POLL_INTERVAL);
    }
    Ok(())
}

fn move_pointer(running: &RunningCompositor, (x, y): (f64, f64)) -> TestResult<()> {
    described(running.move_pointer_to(x, y))
}

fn window_geometry(running: &RunningCompositor) -> TestResult<Rectangle> {
    let records = described(running.window_list_snapshot())?;
    let record = records.first().ok_or("no window is listed")?;
    let geometry = described(running.window_geometry(record.identifier))?;
    geometry.ok_or_else(|| "the window has no geometry".to_owned())
}

fn has_entered_again(window: &TestWindow) -> bool {
    let events = window.pointer_events();
    let left = events
        .iter()
        .rposition(|event| matches!(event, PointerEvent::Leave));
    let entered = events
        .iter()
        .rposition(|event| matches!(event, PointerEvent::Enter { .. }));
    left.is_some() && entered > left
}

fn drag_under_resting_point(
    running: &RunningCompositor,
    client: &mut TestClient,
    (window, resting_point): (&TestWindow, (f64, f64)),
) -> TestResult<()> {
    let geometry = window_geometry(running)?;
    let grabbed = (
        f64::from(geometry.x + GRAB_OFFSET.0),
        f64::from(geometry.y + GRAB_OFFSET.1),
    );
    move_pointer(running, grabbed)?;
    described(running.press_pointer_button(LEFT_BUTTON))?;
    wait_until(client, |client| client.latest_press_serial() != 0)?;
    described(client.request_move(window, client.latest_press_serial()))?;
    move_pointer(running, resting_point)?;
    described(running.release_pointer_button(LEFT_BUTTON))?;
    wait_until(client, |_| has_entered_again(window))
}

pub fn side_by_side_outputs() -> Vec<OutputRecord> {
    vec![
        output(1, "TEST-1", (1280, 720, 1.0)),
        output(2, "TEST-2", (1280, 720, 1.0)),
    ]
}

pub fn badged_cursor_across_seam(
    name: &str,
    badge_position: (i32, i32),
) -> TestResult<CursorOverWindow> {
    let badge = CursorBadge::builder()
        .size(BADGE_SIZE)
        .position(badge_position)
        .build();
    let image = CursorImage::builder()
        .size((BADGED_ROOT_EDGE, BADGED_ROOT_EDGE))
        .hotspot(BADGED_ROOT_HOTSPOT)
        .badge(badge)
        .build();
    cursor_over_window((name, side_by_side_outputs()), RESTING_POINT, image)
}

pub fn cursor_over_window(
    (name, outputs): (&str, Vec<OutputRecord>),
    resting_point: (f64, f64),
    image: CursorImage,
) -> TestResult<CursorOverWindow> {
    let running = described(start_with_outputs(name, outputs))?;
    let mut client = described(TestClient::connect(running.socket_path()))?;
    let request = WindowRequest::builder()
        .title("Under the cursor")
        .application_identifier("org.openlde.CursorOutputs")
        .width(WINDOW_SIZE.0)
        .height(WINDOW_SIZE.1)
        .colour(Colour::opaque(90, 60, 30))
        .build();
    let window = described(client.open_window(&request))?;
    drag_under_resting_point(&running, &mut client, (&window, resting_point))?;
    described(client.set_cursor_image(image))?;
    Ok((running, client, window))
}
