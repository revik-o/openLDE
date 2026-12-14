use std::fmt::Debug;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{OPEN_WINDOW_DEADLINE, TestClient, TestClientError, TestWindow};
use openlde_window_management::Rectangle;

use crate::support::start_compositor;
use crate::temporary_compositor::TemporaryCompositor;

mod application_window;
mod selection;

use application_window::open_application;
pub use selection::Selection;

type Received = Option<Vec<u8>>;
type Pasted = Option<(Vec<String>, Received)>;

pub const PLAIN_TEXT: &str = "text/plain;charset=utf-8";
pub const COPIED: &[u8] = b"copied between two applications";
const LEFT_BUTTON: u32 = 0x110;
const INSET: f64 = 4.0;
const SETTLE_TIME: Duration = Duration::from_millis(200);
const POLL_INTERVAL: Duration = Duration::from_millis(5);
const SOURCE_TITLE: &str = "Source";
const TARGET_TITLE: &str = "Target";

fn top_left(bounds: Rectangle) -> (f64, f64) {
    (f64::from(bounds.x) + INSET, f64::from(bounds.y) + INSET)
}

fn bottom_right(bounds: Rectangle) -> (f64, f64) {
    (
        f64::from(bounds.x + bounds.width) - INSET,
        f64::from(bounds.y + bounds.height) - INSET,
    )
}

fn described(error: impl Debug) -> String {
    format!("{error:?}")
}

#[derive(Builder)]
pub struct Applications {
    running: TemporaryCompositor,
    source_client: TestClient,
    target_client: TestClient,
    source_window: TestWindow,
    target_window: TestWindow,
}

impl Applications {
    pub fn open(name: &str) -> Result<Self, String> {
        let running = start_compositor(name).map_err(described)?;
        let (source_client, source_window) =
            open_application(&running, SOURCE_TITLE).map_err(described)?;
        let (target_client, target_window) =
            open_application(&running, TARGET_TITLE).map_err(described)?;
        Ok(Self::builder()
            .running(running)
            .source_client(source_client)
            .target_client(target_client)
            .source_window(source_window)
            .target_window(target_window)
            .build())
    }

    pub fn copy_from_source(&self, selection: &Selection) -> Result<(), CompositorError> {
        self.click(SOURCE_TITLE, top_left)?;
        selection.set(&self.source_window, (PLAIN_TEXT, COPIED));
        Ok(())
    }

    pub fn focus_target(&self) -> Result<(), CompositorError> {
        self.click(TARGET_TITLE, bottom_right)
    }

    pub fn source_offered(&self, selection: &Selection) -> Vec<String> {
        selection.offered(&self.source_window)
    }

    pub fn target_offered(&self, selection: &Selection) -> Vec<String> {
        selection.offered(&self.target_window)
    }

    pub fn wait_until(&mut self, done: impl Fn(&Self) -> bool) -> Result<(), TestClientError> {
        let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
        while !done(self) && Instant::now() < deadline {
            self.dispatch_both()?;
            sleep(POLL_INTERVAL);
        }
        self.dispatch_both()
    }

    pub fn settle(&mut self) -> Result<(), TestClientError> {
        let deadline = Instant::now() + SETTLE_TIME;
        while Instant::now() < deadline {
            self.dispatch_both()?;
            sleep(POLL_INTERVAL);
        }
        Ok(())
    }

    pub fn receive_in_target(&mut self, selection: &Selection) -> Received {
        let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
        let mut received = None;
        while received.is_none() && Instant::now() < deadline {
            self.dispatch_both().ok()?;
            received = selection.receive(&self.target_window, PLAIN_TEXT);
            sleep(POLL_INTERVAL);
        }
        received
    }

    pub fn paste_after_focusing_target(&mut self, selection: &Selection) -> Pasted {
        self.copy_from_source(selection).ok()?;
        self.focus_target().ok()?;
        self.wait_until(|applications| !applications.target_offered(selection).is_empty())
            .ok()?;
        let offered = self.target_offered(selection);
        Some((offered, self.receive_in_target(selection)))
    }

    fn click(
        &self,
        title: &str,
        anchor: fn(Rectangle) -> (f64, f64),
    ) -> Result<(), CompositorError> {
        let bounds = self
            .running
            .window_list_snapshot()?
            .into_iter()
            .filter(|record| record.title == title)
            .find_map(|record| self.running.window_geometry(record.identifier).ok()?)
            .ok_or(CompositorError::Unavailable)?;
        let (horizontal, vertical) = anchor(bounds);
        self.running.move_pointer_to(horizontal, vertical)?;
        [
            RunningCompositor::press_pointer_button,
            RunningCompositor::release_pointer_button,
        ]
        .into_iter()
        .try_for_each(|action| action(&self.running, LEFT_BUTTON))
    }

    fn dispatch_both(&mut self) -> Result<(), TestClientError> {
        self.source_client.dispatch_pending()?;
        self.target_client.dispatch_pending()
    }
}
