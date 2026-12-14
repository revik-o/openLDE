use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{TestClient, TestWindow};
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle, WindowState};

use super::records::{Placement, output};
use super::state_client::StateClient;
use super::window_driver::{WINDOW_TITLE, drag_right, drag_to, open_window, settle};
use crate::screens_support::start_with_outputs;

const LEFT_ALONE: &str = "Left alone";
const MOVED: &str = "Moved by hand";

type Shown = (Placement, Option<WindowState>, bool);
type Frames = (Option<Rectangle>, Option<Rectangle>);
type Origin = Option<(i32, i32)>;
type Origins = (Origin, Origin, Origin);

pub fn maximized_window_replugged() -> Option<(Shown, Shown)> {
    let outputs = vec![output(1, (1280, 800)), output(2, (1024, 768))];
    let running = start_with_outputs("hotplug-return", outputs).ok()?;
    let mut client = StateClient::open(running.socket_path(), WINDOW_TITLE).ok()?;
    client.drag_right(&running, (WINDOW_TITLE, 1280))?;
    running.maximize_window(WINDOW_TITLE).ok()?;
    client.settle().ok()?;
    running.disconnect_output(OutputIdentifier::new(2)).ok()?;
    client.settle().ok()?;
    plug_second_in(&running, (1024, 768))?;
    client.settle().ok()?;
    let seen = shown(&running, &client)?;
    running.stop().ok()?;
    let usable_area = Rectangle::builder().x(1280).y(0).width(1024).height(768);
    let placement = (Some((1024, 768)), Some(usable_area.build()));
    Some((seen, (placement, Some(WindowState::Maximized), true)))
}

pub fn stranded_window_replugged() -> Option<(Origins, Origins)> {
    let outputs = vec![output(1, (1280, 1080)), output(2, (1024, 768))];
    let running = start_with_outputs("hotplug-stranded", outputs).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let window = open_window(&mut client, (WINDOW_TITLE, (400, 200)))?;
    let target = (WINDOW_TITLE, (1400, 700));
    drag_to(&running, (&mut client, &window), target)?;
    let before = origin(&running);
    unplug_second(&running, &mut client)?;
    let removed = origin(&running);
    plug_second_in(&running, (1024, 768))?;
    settle(&mut client)?;
    let seen = (before, removed, origin(&running));
    running.stop().ok()?;
    let expected = (Some((1400, 700)), Some((880, 700)), Some((1400, 700)));
    Some((seen, expected))
}

pub fn moved_window_replugged() -> Option<(Frames, Frames)> {
    let outputs = vec![output(1, (1280, 800)), output(2, (1280, 800))];
    let running = start_with_outputs("hotplug-moved", outputs).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let _left_alone = open_on_second(&running, &mut client, LEFT_ALONE)?;
    let moved = open_on_second(&running, &mut client, MOVED)?;
    let before = frame(&running, LEFT_ALONE)?;
    unplug_second(&running, &mut client)?;
    drag_right(&running, (&mut client, &moved), (MOVED, 300))?;
    let placed = frame(&running, MOVED)?;
    plug_second_in(&running, (1280, 800))?;
    settle(&mut client)?;
    let seen = (frame(&running, LEFT_ALONE), frame(&running, MOVED));
    running.stop().ok()?;
    Some((seen, (Some(before), Some(placed))))
}

fn shown(running: &RunningCompositor, client: &StateClient) -> Option<Shown> {
    let state = running
        .window_list_snapshot()
        .ok()?
        .into_iter()
        .find(|record| record.title == WINDOW_TITLE)
        .map(|record| record.state);
    let (size, maximized) = client.latest_configure();
    Some(((size, frame(running, WINDOW_TITLE)), state, maximized))
}

fn origin(running: &RunningCompositor) -> Origin {
    frame(running, WINDOW_TITLE).map(|frame| (frame.x, frame.y))
}

fn open_on_second(
    running: &RunningCompositor,
    client: &mut TestClient,
    title: &str,
) -> Option<TestWindow> {
    let window = open_window(client, (title, (200, 100)))?;
    drag_right(running, (client, &window), (title, 1280))?;
    Some(window)
}

fn frame(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    running.window_frame(title).ok().flatten()
}

fn unplug_second(running: &RunningCompositor, client: &mut TestClient) -> Option<()> {
    running.disconnect_output(OutputIdentifier::new(2)).ok()?;
    settle(client)
}

fn plug_second_in(running: &RunningCompositor, size: (u32, u32)) -> Option<()> {
    let record = OutputRecord {
        name: "TEST-2".to_owned(),
        ..output(3, size)
    };
    running.connect_output(record).ok()
}
