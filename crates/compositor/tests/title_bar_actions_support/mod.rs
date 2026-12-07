use std::env::{temp_dir, var_os};
use std::iter::repeat_with;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, PointerEvent, TestClient, TestClientError, TestWindow,
    WindowRequest,
};
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use tempfile::{Builder as TemporaryDirectoryBuilder, TempDir};

pub const KEY_CODE: u32 = 30;
pub const TYPED: [(u32, bool); 2] = [(KEY_CODE, true), (KEY_CODE, false)];
const LEFT_BUTTON: u32 = 0x110;
const EVENT_TIMEOUT: Duration = Duration::from_secs(2);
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
    let parent = var_os("XDG_RUNTIME_DIR").map_or_else(temp_dir, PathBuf::from);
    let runtime_directory = TemporaryDirectoryBuilder::new()
        .prefix("openlde-title-bar-test-")
        .tempdir_in(parent)
        .ok()?;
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
    let deadline = Instant::now() + EVENT_TIMEOUT;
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

pub fn button_event_count(window: &TestWindow) -> usize {
    window
        .pointer_events()
        .iter()
        .filter(|event| matches!(event, PointerEvent::Button { .. }))
        .count()
}

impl TitleBarDesktop {
    pub fn open_window(&mut self, title: &str) -> Result<TestWindow, TestClientError> {
        let request = WindowRequest::builder()
            .title(title)
            .application_identifier("org.openlde.TitleBarActions")
            .width(200)
            .height(120)
            .colour(Colour::opaque(32, 96, 160))
            .decoration(DecorationPreference::ServerSide)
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
