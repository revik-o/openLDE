use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{TestClient, TestWindow};
use openlde_window_management::{Rectangle, WindowIdentifier};

use crate::records::output;
use crate::render_windows_support::{WINDOW_HEIGHT, WINDOW_WIDTH, open_coloured_window};
use crate::screens_support::start_with_outputs;
use crate::temporary_compositor::TemporaryCompositor;
use crate::title_bar_actions_support::{dispatch_until, poll_until, press_count};

pub const PRIMARY_SIZE: (u32, u32) = (1920, 1080);
pub const SECOND_SIZE: (u32, u32) = (800, 600);
pub const PRIMARY_WINDOW_COLOUR: [u8; 4] = [200, 40, 60, 255];
pub const SECOND_WINDOW_COLOUR: [u8; 4] = [30, 180, 90, 255];
pub const BACKGROUND_COLOUR: [u8; 3] = [0, 0, 0];
const GROWTH: u32 = 20;
const LEFT_BUTTON: u32 = 0x110;
const SECOND_CENTRE: (i32, i32) = (2320, 300);
const OTHER_CENTRE: (i32, i32) = (2580, 480);

pub type Scene = (TemporaryCompositor, TestClient, [TestWindow; 2]);
type Placed = (TestWindow, WindowIdentifier);
type PlacedScene = (TemporaryCompositor, TestClient, [Placed; 2]);
type Move = (usize, (i32, i32));

fn centre(area: Rectangle) -> (i32, i32) {
    (area.x + area.width / 2, area.y + area.height / 2)
}

fn geometry_of(running: &RunningCompositor, identifier: WindowIdentifier) -> Option<Rectangle> {
    running.window_geometry(identifier).ok().flatten()
}

fn top_window_identifier(running: &RunningCompositor) -> Option<WindowIdentifier> {
    let top = running.window_list_snapshot().ok()?.into_iter().last()?;
    Some(top.identifier)
}

pub fn top_window_geometry(running: &RunningCompositor) -> Option<Rectangle> {
    geometry_of(running, top_window_identifier(running)?)
}

fn move_pointer(running: &RunningCompositor, (x, y): (i32, i32)) -> Option<()> {
    running.move_pointer_to(f64::from(x), f64::from(y)).ok()
}

fn hold_centre(
    running: &RunningCompositor,
    client: &mut TestClient,
    (window, area): (&TestWindow, Rectangle),
) -> Option<u32> {
    let earlier = press_count(window);
    move_pointer(running, centre(area))?;
    running.press_pointer_button(LEFT_BUTTON).ok()?;
    dispatch_until(client, || press_count(window) > earlier).then(|| client.latest_press_serial())
}

fn drag_to(
    running: &RunningCompositor,
    client: &mut TestClient,
    ((window, identifier), destination): (&Placed, (i32, i32)),
) -> Option<Rectangle> {
    let before = geometry_of(running, *identifier)?;
    let (start_x, start_y) = centre(before);
    let serial = hold_centre(running, client, (window, before))?;
    client.request_move(window, serial).ok()?;
    move_pointer(running, (start_x + 1, start_y + 1))?;
    move_pointer(running, destination)?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    let wanted_x = before.x + destination.0 - start_x;
    poll_until(
        || geometry_of(running, *identifier),
        |frame| frame.x == wanted_x,
    )
}

pub fn grow_window(
    running: &RunningCompositor,
    client: &mut TestClient,
    window: &TestWindow,
) -> Option<Rectangle> {
    let identifier = top_window_identifier(running)?;
    grow_identified(running, client, (window, identifier))
}

pub fn grow_placed(
    running: &RunningCompositor,
    client: &mut TestClient,
    (window, identifier): &Placed,
) -> Option<Rectangle> {
    grow_identified(running, client, (window, *identifier))
}

fn grow_identified(
    running: &RunningCompositor,
    client: &mut TestClient,
    (window, identifier): (&TestWindow, WindowIdentifier),
) -> Option<Rectangle> {
    let before = geometry_of(running, identifier)?;
    client
        .commit_window_size(window, (WINDOW_WIDTH + GROWTH, WINDOW_HEIGHT))
        .ok()?;
    let grown = |frame: &Rectangle| frame.width != before.width;
    poll_until(
        || {
            let dispatched = client.dispatch_pending();
            dispatched.ok().and(geometry_of(running, identifier))
        },
        grown,
    )
}

pub fn second_output_point(window: Rectangle) -> Option<(u32, u32)> {
    let x = u32::try_from(window.x + window.width / 2 - PRIMARY_SIZE.0.cast_signed()).ok()?;
    let y = u32::try_from(window.y + window.height / 2).ok()?;
    Some((x, y))
}

pub fn window_spot(running: &RunningCompositor, (_, identifier): &Placed) -> Option<(u32, u32)> {
    second_output_point(geometry_of(running, *identifier)?)
}

fn start_moved_scene(name: &str, moves: &[Move]) -> Option<PlacedScene> {
    let outputs = vec![output(1, PRIMARY_SIZE), output(2, SECOND_SIZE)];
    let running = start_with_outputs(name, outputs).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let primary = open_coloured_window(&mut client, PRIMARY_WINDOW_COLOUR).ok()?;
    let second = open_coloured_window(&mut client, SECOND_WINDOW_COLOUR).ok()?;
    let identifiers = running.window_list_snapshot().ok()?.into_iter();
    let windows: Vec<Placed> = [primary, second]
        .into_iter()
        .zip(identifiers.map(|record| record.identifier))
        .collect();
    moves.iter().try_for_each(|&(index, destination)| {
        drag_to(&running, &mut client, (windows.get(index)?, destination)).map(drop)
    })?;
    let [first, last]: [Placed; 2] = windows.try_into().ok()?;
    Some((running, client, [first, last]))
}

pub fn start_second_output_scene(name: &str) -> Option<Scene> {
    let (running, client, [primary, second]) = start_moved_scene(name, &[(1, SECOND_CENTRE)])?;
    Some((running, client, [primary.0, second.0]))
}

pub fn start_pair_scene(name: &str) -> Option<PlacedScene> {
    start_moved_scene(name, &[(1, SECOND_CENTRE), (0, OTHER_CENTRE)])
}
