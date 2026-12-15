use std::iter::repeat_with;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, OPEN_WINDOW_DEADLINE, TestClient, TestWindow, WindowRequest,
};
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

use crate::background_support::start_on_background;
use crate::shell_events_support::create_uncommitted_toplevel;

const LEFT_BUTTON: u32 = 0x110;
const TITLE: &str = "Filling";
const CLICK_CHAIN_BREAK: Duration = Duration::from_millis(600);
const POLL_INTERVAL: Duration = Duration::from_millis(5);
const DRAG_AREA_INSET: i32 = 20;
const DRAG_OFFSET: i32 = 40;
pub const FLOATING_CONTENT: (i32, i32) = (200, 120);

type Shown = (bool, Option<Rectangle>);
type Observed = (Shown, Option<(i32, i32)>);

#[derive(Builder)]
pub struct MaximizeDesktop {
    pub window: TestWindow,
    pub client: TestClient,
    pub running: RunningCompositor,
    _runtime_directory: TempDir,
}

pub fn open_maximize_desktop() -> Option<MaximizeDesktop> {
    let (mut client, running, runtime_directory) =
        start_on_background("openlde-maximize-test-", [0, 0, 0, 255])?;
    let request = WindowRequest::builder()
        .title(TITLE)
        .application_identifier("org.openlde.Maximize")
        .width(FLOATING_CONTENT.0.cast_unsigned())
        .height(FLOATING_CONTENT.1.cast_unsigned())
        .colour(Colour::opaque(32, 96, 160))
        .decoration(DecorationPreference::ServerSide)
        .build();
    let window = client.open_window(&request).ok()?;
    let desktop = MaximizeDesktop::builder()
        .window(window)
        .client(client)
        .running(running)
        .runtime_directory(runtime_directory)
        .build();
    Some(desktop)
}

pub fn bar_height() -> i32 {
    TitleBarTokens::for_scheme(ColourScheme::DEFAULT)
        .height()
        .cast_signed()
}

pub fn observed(maximized: bool, frame: Rectangle) -> Observed {
    let content = (frame.width, frame.height - bar_height());
    ((maximized, Some(frame)), Some(content))
}

pub fn drag_area_point(frame: Rectangle) -> (i32, i32) {
    (frame.x + DRAG_AREA_INSET, frame.y + bar_height() / 2)
}

pub fn title_bottom_point(frame: Rectangle) -> (i32, i32) {
    (frame.x + DRAG_AREA_INSET, frame.y + bar_height() - 1)
}

pub fn further_along((x, y): (i32, i32)) -> (i32, i32) {
    (x + DRAG_OFFSET, y)
}

pub fn dragged(frame: Rectangle) -> Rectangle {
    Rectangle {
        x: frame.x + DRAG_OFFSET,
        y: frame.y + DRAG_OFFSET,
        ..frame
    }
}

pub fn break_click_chain() {
    sleep(CLICK_CHAIN_BREAK);
}

fn move_to(running: &RunningCompositor, (x, y): (i32, i32)) -> Option<()> {
    running.move_pointer_to(f64::from(x), f64::from(y)).ok()
}

pub fn early_request_configures(running: &RunningCompositor) -> Option<(usize, usize)> {
    let (mut queue, mut events, surface, toplevel) =
        create_uncommitted_toplevel(running.socket_path()).ok()?;
    toplevel.set_maximized();
    toplevel.unset_maximized();
    queue.roundtrip(&mut events).ok()?;
    let before_commit = events.configures.len();
    surface.commit();
    queue.roundtrip(&mut events).ok()?;
    Some((before_commit, events.configures.len()))
}

impl MaximizeDesktop {
    pub fn frame(&self) -> Option<Rectangle> {
        self.running.window_frame(TITLE).ok()?
    }

    pub fn usable_area(&self) -> Option<Rectangle> {
        let capture = self.running.render_frame().ok()?;
        let area = Rectangle::builder()
            .x(0)
            .y(0)
            .width(capture.width().cast_signed())
            .height(capture.height().cast_signed())
            .build();
        Some(area)
    }

    pub fn maximize_by_request(&mut self) -> Option<Rectangle> {
        let filling = self.usable_area()?;
        self.client.request_maximize(&self.window).ok()?;
        self.observe_once_shown((true, Some(filling)));
        Some(filling)
    }

    pub fn click(&self, (x, y): (i32, i32)) -> Option<()> {
        self.running
            .move_pointer_to(f64::from(x), f64::from(y))
            .and_then(|()| self.running.press_pointer_button(LEFT_BUTTON))
            .and_then(|()| self.running.release_pointer_button(LEFT_BUTTON))
            .ok()
    }

    pub fn drag_from(&self, (x, y): (i32, i32)) -> Option<Rectangle> {
        self.press_move_release((x, y), (x + DRAG_OFFSET, y + DRAG_OFFSET))
    }

    pub fn press_move_release(&self, start: (i32, i32), end: (i32, i32)) -> Option<Rectangle> {
        move_to(&self.running, start)?;
        self.running.press_pointer_button(LEFT_BUTTON).ok()?;
        move_to(&self.running, end)?;
        let held = self.frame();
        self.running.release_pointer_button(LEFT_BUTTON).ok()?;
        held
    }

    pub fn click_twice(&self, first: (i32, i32), second: (i32, i32)) -> Option<()> {
        self.click(first)?;
        self.click(second)
    }

    pub fn drag_after_slow_click(&self, point: (i32, i32)) -> Option<Rectangle> {
        self.click(point)?;
        break_click_chain();
        self.drag_from(point)
    }

    pub fn settled_after_clicks(&mut self, first: (i32, i32), second: (i32, i32)) -> Option<Shown> {
        self.click_twice(first, second)?;
        Some(self.settled())
    }

    pub fn settled_after_slow_clicks(&mut self, point: (i32, i32)) -> Option<(Shown, usize)> {
        let configured_before = self.window.maximized_configures().len();
        self.click(point)?;
        break_click_chain();
        self.click(point)?;
        let shown = self.settled();
        Some((shown, self.maximized_configures_since(configured_before)))
    }

    pub fn maximized_after_click_press_and_focus_loss(
        &mut self,
        point: (i32, i32),
    ) -> Option<(Shown, usize)> {
        self.maximize_by_request()?;
        let configured_before = self.window.maximized_configures().len();
        self.click(point)?;
        move_to(&self.running, point)?;
        self.running.press_pointer_button(LEFT_BUTTON).ok()?;
        self.running.pause_session().ok()?;
        let released = self.settled();
        Some((
            released,
            self.unmaximized_configures_since(configured_before),
        ))
    }

    pub fn click_maximize_button(&self) -> Option<()> {
        let frame = self.frame()?;
        let (left, top, width, height) = TitleBarLayout::builder()
            .window_width(frame.width.cast_unsigned())
            .tokens(TitleBarTokens::for_scheme(ColourScheme::DEFAULT))
            .build()
            .button_bounds(TitleBarPart::Maximize)?;
        self.click((
            frame.x + left + width.cast_signed() / 2,
            frame.y + top + height.cast_signed() / 2,
        ))
    }

    pub fn settled(&mut self) -> Shown {
        let _ = self
            .client
            .global_interfaces()
            .and_then(|_| self.client.dispatch_pending())
            .and_then(|()| self.client.global_interfaces());
        (self.window.configured_maximized(), self.frame())
    }

    pub fn unmaximized_configures_since(&self, earlier: usize) -> usize {
        self.configures_since(earlier, false)
    }

    pub fn maximized_configures_since(&self, earlier: usize) -> usize {
        self.configures_since(earlier, true)
    }

    fn configures_since(&self, earlier: usize, state: bool) -> usize {
        self.window
            .maximized_configures()
            .iter()
            .skip(earlier)
            .filter(|&&maximized| maximized == state)
            .count()
    }

    pub fn observe_once_shown(&mut self, awaited: Shown) -> Observed {
        self.observe_until(|(shown, _)| *shown == awaited)
    }

    pub fn observe_once_configured(&mut self, awaited: (i32, i32)) -> Observed {
        self.observe_until(|(_, size)| *size == Some(awaited))
    }

    fn observe_until(&mut self, reached: impl Fn(&Observed) -> bool) -> Observed {
        let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
        repeat_with(|| {
            sleep(POLL_INTERVAL);
            let observed = (self.settled(), self.window.latest_configure_size());
            (observed, Instant::now() >= deadline)
        })
        .find(|(observed, expired)| *expired || reached(observed))
        .map_or(((false, None), None), |(observed, _)| observed)
    }
}
