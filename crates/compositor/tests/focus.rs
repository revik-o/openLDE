mod support;

use std::iter::repeat_with;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};
use openlde_window_management::Rectangle;

use support::start_compositor;

const KEY_CODE: u32 = 30;
const LEFT_BUTTON: u32 = 0x110;
const EVENT_TIMEOUT: Duration = Duration::from_secs(2);
const POLL_INTERVAL: Duration = Duration::from_millis(5);
const INSET: i32 = 4;
const COLOURS: [[u8; 3]; 3] = [[200, 40, 60], [30, 180, 90], [40, 80, 200]];
const TYPED: [(u32, bool); 2] = [(KEY_CODE, true), (KEY_CODE, false)];

#[derive(Builder)]
struct FocusDesktop {
    running: RunningCompositor,
    client: TestClient,
    windows: Vec<TestWindow>,
}

fn open_coloured_window(
    client: &mut TestClient,
    (title, [red, green, blue]): (&str, [u8; 3]),
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Focused")
        .width(200)
        .height(100)
        .colour(Colour::opaque(red, green, blue))
        .build();
    client.open_window(&request)
}

fn geometry_of(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    let record = running
        .window_list_snapshot()
        .ok()?
        .into_iter()
        .find(|record| record.title == title)?;
    running.window_geometry(record.identifier).ok()?
}

fn titles_bottom_to_top(running: &RunningCompositor) -> Vec<String> {
    running
        .window_list_snapshot()
        .map(|records| records.into_iter().map(|record| record.title).collect())
        .unwrap_or_default()
}

fn open_desktop(name: &str, count: usize) -> Option<FocusDesktop> {
    let running = start_compositor(name).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let windows = COLOURS
        .into_iter()
        .take(count)
        .enumerate()
        .map(|(index, colour)| {
            open_coloured_window(&mut client, (&format!("Window {index}"), colour))
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let desktop = FocusDesktop::builder()
        .running(running)
        .client(client)
        .windows(windows)
        .build();
    assert!(
        (1..count).all(|index| {
            let (lower, upper) = (desktop.geometry(index - 1), desktop.geometry(index));
            lower.x + INSET < upper.x && lower.y + INSET < upper.y
        }),
        "the test needs windows that cascade from the top left"
    );
    Some(desktop)
}

fn dispatch_while(
    client: &mut TestClient,
    waiting: impl Fn() -> bool,
) -> Result<(), TestClientError> {
    let deadline = Instant::now() + EVENT_TIMEOUT;
    repeat_with(|| waiting() && Instant::now() < deadline)
        .take_while(|&keep_going| keep_going)
        .try_for_each(|_| {
            sleep(POLL_INTERVAL);
            client.dispatch_pending()
        })?;
    client.dispatch_pending()
}

impl FocusDesktop {
    fn geometry(&self, index: usize) -> Rectangle {
        geometry_of(&self.running, &format!("Window {index}")).unwrap_or_default()
    }

    fn click_window(&self, index: usize) -> Result<(), CompositorError> {
        let geometry = self.geometry(index);
        self.running
            .move_pointer_to(f64::from(geometry.x + INSET), f64::from(geometry.y + INSET))?;
        self.running.press_pointer_button(LEFT_BUTTON)?;
        self.running.release_pointer_button(LEFT_BUTTON)
    }

    fn type_key(&mut self, receiver: usize) -> Result<(), CompositorError> {
        self.running.press_key(KEY_CODE)?;
        self.running.release_key(KEY_CODE)?;
        let windows = &self.windows;
        dispatch_while(&mut self.client, || {
            windows
                .get(receiver)
                .is_none_or(|window| window.received_keys().len() < TYPED.len())
        })
        .map_err(|_| CompositorError::Unavailable)
    }

    fn typed_keys(&self) -> Vec<Vec<(u32, bool)>> {
        self.windows.iter().map(TestWindow::received_keys).collect()
    }
}

#[test]
fn new_window_receives_keyboard_focus() {
    let mut desktop = open_desktop("focus-new-window", 2).expect("map two windows");

    desktop.type_key(1).expect("type a key");

    assert_eq!(
        desktop.typed_keys(),
        vec![Vec::new(), TYPED.to_vec()],
        "the window mapped last did not receive the key press and release alone"
    );
}

#[test]
fn click_moves_keyboard_focus() {
    let mut desktop = open_desktop("focus-click", 2).expect("map two windows");
    let overlap = desktop.geometry(1);

    desktop.click_window(0).expect("click the lower window");
    desktop.type_key(0).expect("type a key");
    let frame = desktop.running.render_frame().expect("render a frame");

    assert_eq!(
        desktop.typed_keys(),
        vec![TYPED.to_vec(), Vec::new()],
        "the clicked window did not receive the key press and release alone"
    );
    assert_eq!(
        titles_bottom_to_top(&desktop.running),
        vec!["Window 1".to_owned(), "Window 0".to_owned()],
        "the clicked window was not raised to the top of the window list"
    );
    let [red, green, blue] = COLOURS[0];
    assert_eq!(
        frame.pixel_at(
            u32::try_from(overlap.x + INSET).unwrap_or_default(),
            u32::try_from(overlap.y + INSET).unwrap_or_default()
        ),
        Some([red, green, blue, 255]),
        "the clicked window was not drawn above the other where they overlap"
    );
}

#[test]
fn closing_the_focused_window_focuses_the_next() {
    let mut desktop = open_desktop("focus-close", 3).expect("map three windows");

    desktop.click_window(1).expect("click the middle window");
    desktop.click_window(0).expect("click the lowest window");
    let closed = desktop.windows.remove(0);
    drop(closed);
    let remaining = desktop.windows.len();
    let running = &desktop.running;
    dispatch_while(&mut desktop.client, || {
        running
            .window_list_snapshot()
            .is_ok_and(|records| records.len() > remaining)
    })
    .expect("wait for the window to close");
    desktop.type_key(0).expect("type a key");

    assert_eq!(
        desktop.typed_keys(),
        vec![TYPED.to_vec(), Vec::new()],
        "the window below the closed one did not receive the key press and release alone"
    );
}
