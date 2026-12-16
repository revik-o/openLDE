mod output_mode_changes_support;
#[expect(
    dead_code,
    reason = "this test binary uses only the output record builder of the hotplug helpers"
)]
#[path = "output_hotplug_support/records.rs"]
mod records;
mod registry_support;
mod screens_support;
mod temporary_compositor;
#[expect(
    dead_code,
    reason = "this test binary uses only the window helpers of the hotplug driver"
)]
#[path = "output_hotplug_support/window_driver.rs"]
mod window_driver;

use bon::Builder;
use openlde_end_to_end_testing::{ResizeEdge, TestClient, TestWindow};
use openlde_window_management::Rectangle;
use output_mode_changes_support::LastOutput;
use output_mode_changes_support::announcement::Announcement;
use output_mode_changes_support::edge_resize::{kept_across_shift, resize_across_primary_change};
use records::output;
use screens_support::start_with_outputs;
use temporary_compositor::TemporaryCompositor;
use window_driver::{drag_to, open_window, settle};

const PRIMARY: (u32, u32) = (1280, 720);
const GROWN_PRIMARY: (u32, u32) = (1920, 1080);
const SHRUNK_PRIMARY: (u32, u32) = (1600, 900);
const SECOND: (u32, u32) = (1024, 768);
const CONTENT: (u32, u32) = (200, 100);
const FILLING: &str = "Filling";
const FLOATING: &str = "Floating";
const FILLING_START: (i32, i32) = (1380, 80);
const FLOATING_START: (i32, i32) = (1500, 200);
const DRAGGED: (i32, i32) = (60, 40);
const DRAGGED_DOWN: i32 = 600;
const REACHED: (i32, i32) = (
    CONTENT.0.cast_signed() + DRAGGED.0,
    CONTENT.1.cast_signed() + DRAGGED.1,
);
const REACHED_DOWN: (i32, i32) = (REACHED.0, REACHED.1 + DRAGGED_DOWN);
const GROWTH: i32 = GROWN_PRIMARY.0.cast_signed() - PRIMARY.0.cast_signed();
const SHRINKAGE: i32 = SHRUNK_PRIMARY.0.cast_signed() - GROWN_PRIMARY.0.cast_signed();

type Heard = Vec<Announcement>;

#[derive(Builder)]
struct Neighbours {
    filling: TestWindow,
    _floating: TestWindow,
    client: TestClient,
    running: TemporaryCompositor,
}

#[derive(Builder, Clone, Copy, Debug, PartialEq)]
struct Shown {
    maximized_frame: Option<Rectangle>,
    configured_size: Option<(i32, i32)>,
    configured_maximized: bool,
    floating_frame: Option<Rectangle>,
    new_configures: usize,
}

impl Shown {
    fn moved_right(self, distance: i32) -> Self {
        let moved = |frame: Rectangle| Rectangle {
            x: frame.x + distance,
            ..frame
        };
        Self {
            maximized_frame: self.maximized_frame.map(moved),
            floating_frame: self.floating_frame.map(moved),
            ..self
        }
    }
}

impl Neighbours {
    fn observe(&mut self, earlier_configures: usize) -> Option<Shown> {
        settle(&mut self.client)?;
        let shown = Shown::builder()
            .maybe_maximized_frame(self.running.window_frame(FILLING).ok()?)
            .maybe_configured_size(self.filling.latest_configure_size())
            .configured_maximized(self.filling.configured_maximized())
            .maybe_floating_frame(self.running.window_frame(FLOATING).ok()?)
            .new_configures(self.filling.maximized_configures().len() - earlier_configures);
        Some(shown.build())
    }

    fn change_primary(&mut self, (width, height): (u32, u32)) -> Option<Shown> {
        let earlier_configures = self.filling.maximized_configures().len();
        self.running.resize_host(width, height).ok()?;
        self.observe(earlier_configures)
    }
}

fn start_side_by_side(name: &str) -> Option<TemporaryCompositor> {
    start_with_outputs(name, vec![output(1, PRIMARY), output(2, SECOND)]).ok()
}

fn open_on_second_output() -> Option<Neighbours> {
    let running = start_side_by_side("mode-windows")?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let filling = open_window(&mut client, (FILLING, CONTENT))?;
    drag_to(&running, (&mut client, &filling), (FILLING, FILLING_START))?;
    running.maximize_window(FILLING).ok()?;
    let floating = open_window(&mut client, (FLOATING, CONTENT))?;
    drag_to(
        &running,
        (&mut client, &floating),
        (FLOATING, FLOATING_START),
    )?;
    let neighbours = Neighbours::builder()
        .filling(filling)
        .floating(floating)
        .client(client)
        .running(running);
    Some(neighbours.build())
}

fn open_floating_on_second_output() -> Option<(TemporaryCompositor, TestClient, TestWindow)> {
    let running = start_side_by_side("mode-resize")?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let window = open_window(&mut client, (FLOATING, CONTENT))?;
    drag_to(&running, (&mut client, &window), (FLOATING, FLOATING_START))?;
    Some((running, client, window))
}

fn dragged_frames(start: Rectangle) -> (Rectangle, Rectangle) {
    let grown = Rectangle {
        width: start.width + DRAGGED.0,
        height: start.height + DRAGGED.1,
        ..start
    };
    let tall = Rectangle {
        x: grown.x + GROWTH,
        height: grown.height + DRAGGED_DOWN,
        ..grown
    };
    (grown, tall)
}

fn announced_to_the_second_output() -> Option<(Heard, Heard)> {
    let running = start_side_by_side("mode-announcement")?;
    let mut second = LastOutput::bind(running.socket_path())?;
    let bound = second.heard()?;
    running.resize_host(GROWN_PRIMARY.0, GROWN_PRIMARY.1).ok()?;
    Some((bound, second.heard()?))
}

fn followed_by_done(heard: &[Announcement], wanted: &Announcement) -> bool {
    heard
        .iter()
        .skip_while(|announcement| *announcement != wanted)
        .any(|announcement| *announcement == Announcement::Done)
}

#[test]
fn a_neighbour_moved_by_a_mode_change_announces_its_new_position() {
    let (bound, changed) = announced_to_the_second_output().expect("run the scenario");

    assert!(
        bound.contains(&Announcement::Name("TEST-2".to_owned())),
        "the client must be bound to the second output, but heard {bound:?}"
    );
    let moved_to = GROWN_PRIMARY.0.cast_signed();
    assert_eq!(
        (
            followed_by_done(&changed, &Announcement::Geometry(moved_to, 0)),
            followed_by_done(&changed, &Announcement::LogicalPosition(moved_to, 0)),
        ),
        (true, true),
        "(wl_output.geometry, xdg_output.logical_position) at x = {moved_to} followed by done, after the {PRIMARY:?} primary changed to {GROWN_PRIMARY:?}: the client bound to the second output heard {changed:?}"
    );
}

#[test]
fn windows_on_a_neighbour_moved_by_a_mode_change_move_with_it() {
    let mut neighbours = open_on_second_output().expect("open two windows on the second output");
    let earlier_configures = neighbours.filling.maximized_configures().len();
    let before = neighbours
        .observe(earlier_configures)
        .expect("observe the windows");
    let second_area = Rectangle::builder()
        .x(PRIMARY.0.cast_signed())
        .y(0)
        .width(SECOND.0.cast_signed())
        .height(SECOND.1.cast_signed())
        .build();
    assert_eq!(
        (
            before.configured_maximized,
            before.maximized_frame,
            before.floating_frame.map(|frame| (frame.x, frame.y)),
        ),
        (true, Some(second_area), Some(FLOATING_START)),
        "(configured maximized, maximized frame, floating origin) before the primary changes: both windows must start on the second output"
    );

    let grown = neighbours.change_primary(GROWN_PRIMARY);
    let shrunk = neighbours.change_primary(SHRUNK_PRIMARY);

    let distance = |(width, _): (u32, u32)| (width - PRIMARY.0).cast_signed();
    assert_eq!(
        (grown, shrunk),
        (
            Some(before.moved_right(distance(GROWN_PRIMARY))),
            Some(before.moved_right(distance(SHRUNK_PRIMARY))),
        ),
        "(after the primary changed to {GROWN_PRIMARY:?}, then to {SHRUNK_PRIMARY:?}): both windows must keep their offset inside the second output, and the maximized one must keep its usable area without a new configure"
    );
}

#[test]
fn a_resize_across_a_neighbour_shift_ends_with_a_configure() {
    let (running, mut client, window) =
        open_floating_on_second_output().expect("open a window on the second output");
    let start = running
        .window_frame(FLOATING)
        .ok()
        .flatten()
        .expect("read the frame before the drag");
    let (grown, tall) = dragged_frames(start);
    assert!(
        tall.y + tall.height > SHRUNK_PRIMARY.1.cast_signed(),
        "the resized frame {tall:?} must reach below the shrunk desktop"
    );

    let corner = (ResizeEdge::BottomRight, DRAGGED, GROWN_PRIMARY);
    assert_eq!(
        resize_across_primary_change(&running, (&mut client, &window), (FLOATING, corner)),
        Some(kept_across_shift(grown, REACHED, GROWTH)),
        "(configured resizing, configured size, frame) during the edge drag, then after releasing the button: the resize must end with a configure and keep the size reached on the moved second output"
    );
    let bottom = (ResizeEdge::Bottom, (0, DRAGGED_DOWN), SHRUNK_PRIMARY);
    assert_eq!(
        resize_across_primary_change(&running, (&mut client, &window), (FLOATING, bottom)),
        Some(kept_across_shift(tall, REACHED_DOWN, SHRINKAGE)),
        "(configured resizing, configured size, frame) during a bottom-edge drag, then after releasing it across the primary shrinking to {SHRUNK_PRIMARY:?}: the window must keep its offset inside the second output after the final commit"
    );
}
