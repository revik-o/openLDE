use std::iter::repeat_with;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, OPEN_WINDOW_DEADLINE, PointerEvent, TestClient, TestClientError,
    TestWindow, WindowRequest, runtime_directory,
};
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

mod hover_colours;

pub use hover_colours::{
    bounded_pixels, close_hover_count, colours_at, is_lit, lower_right_inside, settled_close_hover,
};

pub const KEY_CODE: u32 = 30;
pub const TYPED: [(u32, bool); 2] = [(KEY_CODE, true), (KEY_CODE, false)];
pub const DRAG_RIGHT: i32 = 120;
pub const DRAG_DOWN: i32 = 80;
pub const RIGHT_BUTTON: u32 = 0x111;
const LEFT_BUTTON: u32 = 0x110;
const POLL_INTERVAL: Duration = Duration::from_millis(5);
const AWAY_DISTANCE: i32 = 40;
const CONTENT_INSET: i32 = 8;

#[derive(Builder)]
pub struct TitleBarDesktop {
    pub client: TestClient,
    pub running: RunningCompositor,
    _runtime_directory: TempDir,
}

pub fn start_desktop(name: &str) -> Option<TitleBarDesktop> {
    let runtime_directory = runtime_directory("openlde-title-bar-test-").ok()?;
    let running = Compositor::builder()
        .runtime_directory(runtime_directory.path().to_path_buf())
        .socket_name(name)
        .build()
        .start_headless()
        .ok()?;
    let client = TestClient::connect(running.socket_path()).ok()?;
    Some(
        TitleBarDesktop::builder()
            .client(client)
            .running(running)
            .runtime_directory(runtime_directory)
            .build(),
    )
}

pub fn poll_until<Value>(
    mut produce: impl FnMut() -> Option<Value>,
    accept: impl Fn(&Value) -> bool,
) -> Option<Value> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    repeat_with(|| {
        sleep(POLL_INTERVAL);
        (produce(), Instant::now() >= deadline)
    })
    .find(|(value, expired)| *expired || value.as_ref().is_some_and(&accept))
    .and_then(|(value, _)| value)
}

pub fn dispatch_until(client: &mut TestClient, done: impl Fn() -> bool) -> bool {
    poll_until(
        || client.dispatch_pending().ok().map(|()| done()),
        |&finished| finished,
    )
    .unwrap_or(false)
}

pub fn frame_of(running: &RunningCompositor, title: &str) -> Option<Rectangle> {
    running.window_frame(title).ok()?
}

pub fn titles_bottom_to_top(running: &RunningCompositor) -> Vec<String> {
    running
        .window_list_snapshot()
        .unwrap_or_default()
        .into_iter()
        .map(|record| record.title)
        .collect()
}

pub fn close_button_bounds(frame: Rectangle) -> Option<(i32, i32, u32, u32)> {
    TitleBarLayout::builder()
        .window_width(frame.width.cast_unsigned())
        .tokens(TitleBarTokens::for_scheme(ColourScheme::Light))
        .build()
        .button_bounds(TitleBarPart::Close)
        .map(|(left, top, width, height)| (left + frame.x, top + frame.y, width, height))
}

pub fn close_button_centre(frame: Rectangle) -> Option<(i32, i32)> {
    close_button_bounds(frame).map(|(left, top, width, height)| {
        (
            left + width.cast_signed() / 2,
            top + height.cast_signed() / 2,
        )
    })
}

pub fn drag_area_point(frame: Rectangle) -> (i32, i32) {
    let bar_height = TitleBarTokens::for_scheme(ColourScheme::Light).height();
    (
        frame.x + AWAY_DISTANCE / 2,
        frame.y + bar_height.cast_signed() / 2,
    )
}

pub fn content_point(frame: Rectangle) -> (i32, i32) {
    let bar_height = TitleBarTokens::for_scheme(ColourScheme::Light).height();
    (
        frame.x + CONTENT_INSET,
        frame.y + bar_height.cast_signed() + CONTENT_INSET,
    )
}

pub fn point_beside(frame: Rectangle) -> (i32, i32) {
    (
        frame.x + frame.width + AWAY_DISTANCE,
        frame.y + AWAY_DISTANCE / 2,
    )
}

pub fn shifted(frame: Rectangle) -> Rectangle {
    moved_by(frame, (DRAG_RIGHT, DRAG_DOWN))
}

pub fn moved_by(frame: Rectangle, (right, down): (i32, i32)) -> Rectangle {
    Rectangle::builder()
        .x(frame.x + right)
        .y(frame.y + down)
        .width(frame.width)
        .height(frame.height)
        .build()
}

pub fn press_count(window: &TestWindow) -> usize {
    buttons_where(window, |pressed| pressed)
}

pub fn button_event_count(window: &TestWindow) -> usize {
    buttons_where(window, |_| true)
}

pub fn holds_pointer(window: &TestWindow) -> bool {
    window
        .pointer_events()
        .iter()
        .rev()
        .find_map(|event| match event {
            PointerEvent::Enter { .. } => Some(true),
            PointerEvent::Leave => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

fn buttons_where(window: &TestWindow, accept: impl Fn(bool) -> bool) -> usize {
    window
        .pointer_events()
        .iter()
        .filter(|event| matches!(event, PointerEvent::Button { pressed, .. } if accept(*pressed)))
        .count()
}

impl TitleBarDesktop {
    pub fn open_window(&mut self, title: &str) -> Result<TestWindow, TestClientError> {
        self.open_decorated_window(title, DecorationPreference::ServerSide)
    }

    pub fn open_decorated_window(
        &mut self,
        title: &str,
        decoration: DecorationPreference,
    ) -> Result<TestWindow, TestClientError> {
        let request = WindowRequest::builder()
            .title(title)
            .application_identifier("org.openlde.TitleBarActions")
            .width(200)
            .height(120)
            .colour(Colour::opaque(32, 96, 160))
            .decoration(decoration)
            .build();
        self.client.open_window(&request)
    }

    pub fn move_pointer(&self, (x, y): (i32, i32)) -> Result<(), CompositorError> {
        self.running.move_pointer_to(f64::from(x), f64::from(y))
    }

    pub fn press_at(&self, point: (i32, i32)) -> Result<(), CompositorError> {
        self.move_pointer(point)
            .and_then(|()| self.running.press_pointer_button(LEFT_BUTTON))
    }

    pub fn release_at(&self, point: (i32, i32)) -> Result<(), CompositorError> {
        self.move_pointer(point)?;
        self.running.release_pointer_button(LEFT_BUTTON)
    }

    pub fn hold_at(&mut self, window: &TestWindow, point: (i32, i32)) -> Option<u32> {
        let earlier = press_count(window);
        self.press_at(point).ok()?;
        dispatch_until(&mut self.client, || press_count(window) > earlier)
            .then(|| self.client.latest_press_serial())
    }

    pub fn stale_press_serial(&mut self, window: &TestWindow, point: (i32, i32)) -> Option<u32> {
        let stale = self.hold_at(window, point)?;
        self.release_at(point).ok()?;
        self.hold_at(window, point).map(|_| stale)
    }

    pub fn drag_held_from(&self, (x, y): (i32, i32)) -> Result<(), CompositorError> {
        self.move_pointer((x + DRAG_RIGHT / 2, y + DRAG_DOWN / 2))?;
        self.release_at((x + DRAG_RIGHT, y + DRAG_DOWN))
    }

    pub fn request_move_and_drag(
        &mut self,
        (window, serial): (&TestWindow, u32),
        held: (i32, i32),
    ) -> Option<()> {
        self.client.request_move(window, serial).ok()?;
        self.drag_held_from(held).ok()
    }

    pub fn click_at(&self, point: (i32, i32)) -> Result<(), CompositorError> {
        self.press_at(point)?;
        self.release_at(point)
    }

    pub fn type_key(&mut self, receiver: &TestWindow) -> Result<(), CompositorError> {
        self.running.press_key(KEY_CODE)?;
        self.running.release_key(KEY_CODE)?;
        dispatch_until(&mut self.client, || {
            receiver.received_keys().len() >= TYPED.len()
        });
        Ok(())
    }
}
