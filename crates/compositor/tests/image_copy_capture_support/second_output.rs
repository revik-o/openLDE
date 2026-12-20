use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{TestClient, TestWindow};
use openlde_window_management::Rectangle;

use crate::records::output;
use crate::render_windows_support::open_coloured_window;
use crate::screens_support::start_with_outputs;
use crate::temporary_compositor::TemporaryCompositor;
use crate::title_bar_actions_support::{dispatch_until, poll_until, press_count};

pub const PRIMARY_SIZE: (u32, u32) = (1920, 1080);
pub const SECOND_SIZE: (u32, u32) = (800, 600);
pub const PRIMARY_WINDOW_COLOUR: [u8; 4] = [200, 40, 60, 255];
pub const SECOND_WINDOW_COLOUR: [u8; 4] = [30, 180, 90, 255];
pub const BACKGROUND_COLOUR: [u8; 3] = [0, 0, 0];
const LEFT_BUTTON: u32 = 0x110;
const SECOND_CENTRE: (i32, i32) = (2320, 300);

pub type Scene = (TemporaryCompositor, TestClient, [TestWindow; 2]);

fn centre(area: Rectangle) -> (i32, i32) {
    (area.x + area.width / 2, area.y + area.height / 2)
}

pub fn top_window_geometry(running: &RunningCompositor) -> Option<Rectangle> {
    let top = running.window_list_snapshot().ok()?.into_iter().last()?;
    running.window_geometry(top.identifier).ok()?
}

fn move_pointer(running: &RunningCompositor, (x, y): (i32, i32)) -> Option<()> {
    running.move_pointer_to(f64::from(x), f64::from(y)).ok()
}

fn hold_centre(
    running: &RunningCompositor,
    client: &mut TestClient,
    window: &TestWindow,
) -> Option<u32> {
    let earlier = press_count(window);
    move_pointer(running, centre(top_window_geometry(running)?))?;
    running.press_pointer_button(LEFT_BUTTON).ok()?;
    dispatch_until(client, || press_count(window) > earlier).then(|| client.latest_press_serial())
}

fn drag_to_second_output(
    running: &RunningCompositor,
    client: &mut TestClient,
    window: &TestWindow,
) -> Option<Rectangle> {
    let before = top_window_geometry(running)?;
    let (start_x, start_y) = centre(before);
    let serial = hold_centre(running, client, window)?;
    client.request_move(window, serial).ok()?;
    move_pointer(running, (start_x + 1, start_y + 1))?;
    move_pointer(running, SECOND_CENTRE)?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    let wanted_x = before.x + SECOND_CENTRE.0 - start_x;
    poll_until(|| top_window_geometry(running), |frame| frame.x == wanted_x)
}

pub fn start_second_output_scene(name: &str) -> Option<Scene> {
    let outputs = vec![output(1, PRIMARY_SIZE), output(2, SECOND_SIZE)];
    let running = start_with_outputs(name, outputs).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let primary = open_coloured_window(&mut client, PRIMARY_WINDOW_COLOUR).ok()?;
    let second = open_coloured_window(&mut client, SECOND_WINDOW_COLOUR).ok()?;
    drag_to_second_output(&running, &mut client, &second)?;
    Some((running, client, [primary, second]))
}
