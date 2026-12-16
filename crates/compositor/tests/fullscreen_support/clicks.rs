use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{OPEN_WINDOW_DEADLINE, PointerEvent, TestClient, TestWindow};

pub const LEFT_BUTTON: u32 = 0x110;
pub const RIGHT_BUTTON: u32 = 0x111;
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub fn click_at(running: &RunningCompositor, (x, y): (i32, i32), button: u32) -> Option<()> {
    running.move_pointer_to(f64::from(x), f64::from(y)).ok()?;
    running.press_pointer_button(button).ok()?;
    running.release_pointer_button(button).ok()
}

fn pressed(window: &TestWindow, wanted: u32) -> bool {
    window.pointer_events().contains(&PointerEvent::Button {
        button: wanted,
        pressed: true,
    })
}

pub fn await_control_press(client: &mut TestClient, windows: &[&TestWindow]) -> Option<bool> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    while !windows.iter().any(|window| pressed(window, RIGHT_BUTTON)) && Instant::now() < deadline {
        client.dispatch_pending().ok()?;
        sleep(POLL_INTERVAL);
    }
    Some(
        windows
            .first()
            .is_some_and(|window| pressed(window, RIGHT_BUTTON)),
    )
}

pub fn events_since(window: &TestWindow, earlier: usize) -> Vec<PointerEvent> {
    window
        .pointer_events()
        .into_iter()
        .skip(earlier)
        .filter(|event| !matches!(event, PointerEvent::Leave))
        .collect()
}
