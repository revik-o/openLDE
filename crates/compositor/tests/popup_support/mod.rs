use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::{
    CapturedFrame, Compositor, CompositorError, HeadlessOutput, RunningCompositor,
};
use openlde_end_to_end_testing::{
    Colour, OPEN_WINDOW_DEADLINE, PointerEvent, Rectangle as RelativeRectangle, TestClient,
    TestClientError, TestWindow, WindowRequest, process_runtime_directory,
};
use openlde_window_management::Rectangle as OutputRectangle;

mod focus_client;
mod focus_events;
mod grab_authority_tests;
mod grab_expiry_tests;
mod grab_handoff_tests;
mod keyboard_focus_tests;
mod shadowed;
mod submenu;
mod two_clients;

pub use focus_client::{FocusClient, destroy_popup};
pub use shadowed::{
    flipping_menu, flipping_request, hover_popup, menu_request, moved_menu, open_shadowed_parent,
    shadowed_inset,
};
pub use submenu::{SUBMENU_COLOUR, flipping_submenu, open_submenus, shadowed_tall_menu};
pub use two_clients::{
    click_inside_popup, click_outside_popup, click_upper_window, open_two_clients,
};

pub const OUTPUT_HEIGHT: i32 = 480;
pub const LEFT_BUTTON: u32 = 0x110;
pub const KEY_CODE: u32 = 30;
pub const PARENT_SIZE: (u32, u32) = (200, 100);
pub const TALL_PARENT_SIZE: (u32, u32) = (200, 400);
pub const MENU_ORIGIN: (u32, u32) = (20, 30);
pub const MENU_SIZE: (u32, u32) = (80, 50);
pub const PARENT_COLOUR: [u8; 4] = [200, 40, 60, 255];
pub const POPUP_COLOUR: [u8; 4] = [240, 200, 20, 255];
const OUTPUT_WIDTH: u32 = 640;
const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub fn start_popup_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let runtime_directory = process_runtime_directory(Path::new(env!("CARGO_TARGET_TMPDIR")), name)
        .map_err(|_| CompositorError::Unavailable)?;
    let height = u32::try_from(OUTPUT_HEIGHT).map_err(|_| CompositorError::Unavailable)?;
    let output = HeadlessOutput::builder()
        .width(OUTPUT_WIDTH)
        .height(height)
        .scale(1.0)
        .build();
    Compositor::builder()
        .headless_output(output)
        .runtime_directory(runtime_directory)
        .socket_name("wl")
        .build()
        .start_headless()
}

pub fn open_parent(
    client: &mut TestClient,
    size: (u32, u32),
) -> Result<TestWindow, TestClientError> {
    open_parent_with_geometry(client, size, None)
}

fn open_parent_with_geometry(
    client: &mut TestClient,
    (width, height): (u32, u32),
    geometry: Option<RelativeRectangle>,
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title("Popup parent")
        .application_identifier("org.openlde.PopupParent")
        .width(width)
        .height(height)
        .colour(Colour::opaque(200, 40, 60))
        .maybe_window_geometry(geometry)
        .build();
    client.open_window(&request)
}

pub fn open_single(
    running: &RunningCompositor,
    size: (u32, u32),
) -> Option<(TestClient, TestWindow, OutputRectangle)> {
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let window = open_parent(&mut client, size).ok()?;
    let geometry = newest_geometry(running)?;
    Some((client, window, geometry))
}

pub fn newest_geometry(running: &RunningCompositor) -> Option<OutputRectangle> {
    let record = running.window_list_snapshot().ok()?.pop()?;
    running.window_geometry(record.identifier).ok()?
}

pub fn relative((x, y): (u32, u32), (width, height): (u32, u32)) -> RelativeRectangle {
    RelativeRectangle {
        x,
        y,
        width,
        height,
    }
}

pub fn on_output(parent: OutputRectangle, area: RelativeRectangle) -> Option<OutputRectangle> {
    Some(
        OutputRectangle::builder()
            .x(parent.x.checked_add(i32::try_from(area.x).ok()?)?)
            .y(parent.y.checked_add(i32::try_from(area.y).ok()?)?)
            .width(i32::try_from(area.width).ok()?)
            .height(i32::try_from(area.height).ok()?)
            .build(),
    )
}

pub fn centre_of(area: OutputRectangle) -> (f64, f64) {
    (
        f64::from(area.x) + f64::from(area.width) / 2.0,
        f64::from(area.y) + f64::from(area.height) / 2.0,
    )
}

pub fn first_wrong_pixel(
    frame: &CapturedFrame,
    area: OutputRectangle,
    colour: [u8; 4],
) -> Option<(i32, i32)> {
    (area.y..area.y + area.height)
        .flat_map(|y| (area.x..area.x + area.width).map(move |x| (x, y)))
        .find(|&position| !pixel_is(frame, position, colour))
}

pub fn pixel_is(frame: &CapturedFrame, (x, y): (i32, i32), colour: [u8; 4]) -> bool {
    match (u32::try_from(x), u32::try_from(y)) {
        (Ok(horizontal), Ok(vertical)) => frame.pixel_at(horizontal, vertical) == Some(colour),
        _ => false,
    }
}

pub fn click_at(running: &RunningCompositor, (x, y): (f64, f64)) -> Result<(), CompositorError> {
    running.move_pointer_to(x, y)?;
    running.press_pointer_button(LEFT_BUTTON)?;
    running.release_pointer_button(LEFT_BUTTON)
}

pub fn motion_reached(events: &[PointerEvent], (x, y): (f64, f64)) -> bool {
    events.contains(&PointerEvent::Motion { x, y })
}

pub fn click_window(
    running: &RunningCompositor,
    (client, window, geometry): (&mut TestClient, &TestWindow, OutputRectangle),
) -> Option<()> {
    click_at(running, centre_of(geometry)).ok()?;
    dispatch_while(client, || {
        pressed_buttons(&window.pointer_events()).is_empty()
    })
    .ok()
}

fn poll(
    mut step: impl FnMut() -> Result<bool, TestClientError>,
    limit: Duration,
) -> Result<(), TestClientError> {
    let started = Instant::now();
    while started.elapsed() < limit && step()? {
        sleep(POLL_INTERVAL);
    }
    Ok(())
}

pub fn dispatch_while(
    client: &mut TestClient,
    waiting: impl Fn() -> bool,
) -> Result<(), TestClientError> {
    poll(
        || {
            let keep_going = waiting();
            if keep_going {
                client.dispatch_pending()?;
            }
            Ok(keep_going)
        },
        OPEN_WINDOW_DEADLINE,
    )
}

pub fn dispatch_both_for(
    first: &mut TestClient,
    second: &mut TestClient,
    duration: Duration,
) -> Result<(), TestClientError> {
    poll(
        || {
            first.dispatch_pending()?;
            second.dispatch_pending()?;
            Ok(true)
        },
        duration,
    )
}

pub fn pressed_buttons(events: &[PointerEvent]) -> Vec<u32> {
    events
        .iter()
        .filter_map(|event| match event {
            PointerEvent::Button {
                button,
                pressed: true,
            } => Some(*button),
            _ => None,
        })
        .collect()
}
