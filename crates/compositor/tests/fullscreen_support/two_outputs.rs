use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestWindow, WindowRequest,
};
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

use super::{Covering, Seen, await_seen, covering_of, covers};
use crate::screens_support::start_with_outputs;
use crate::temporary_compositor::TemporaryCompositor;

const TITLE: &str = "Covering";
const SIZES: [(u32, u32); 2] = [(1280, 800), (1024, 768)];

pub struct TwoOutputs {
    client: TestClient,
    window: TestWindow,
    running: TemporaryCompositor,
}

fn record((identifier, (width, height)): (u64, (u32, u32))) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(output_name(identifier))
        .pixel_width(width)
        .pixel_height(height)
        .scale(1.0)
        .build()
}

fn output_name(identifier: u64) -> String {
    format!("TEST-{identifier}")
}

fn output_area(index: usize) -> Option<Rectangle> {
    let left = SIZES.iter().take(index).map(|size| size.0).sum::<u32>();
    let (width, height) = SIZES.get(index).copied()?;
    let area = Rectangle::builder()
        .x(i32::try_from(left).ok()?)
        .y(0)
        .width(i32::try_from(width).ok()?)
        .height(i32::try_from(height).ok()?)
        .build();
    Some(area)
}

pub fn open_two_outputs() -> Option<TwoOutputs> {
    let records = (1..).zip(SIZES).map(record).collect();
    let running = start_with_outputs("fullscreen-outputs", records).ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let request = WindowRequest::builder()
        .title(TITLE)
        .application_identifier("org.openlde.FullscreenOutputs")
        .width(200)
        .height(120)
        .colour(Colour::opaque(90, 60, 30))
        .decoration(DecorationPreference::ServerSide)
        .build();
    let window = client.open_window(&request).ok()?;
    Some(TwoOutputs {
        client,
        window,
        running,
    })
}

impl TwoOutputs {
    fn observe(&mut self) -> Seen {
        let _ = self
            .client
            .global_interfaces()
            .and_then(|_| self.client.dispatch_pending())
            .and_then(|()| self.client.global_interfaces());
        let frame = self.running.window_frame(TITLE).ok().flatten();
        let fullscreen = self.window.configured_fullscreen();
        let maximized = self.window.configured_maximized();
        let size = self.window.latest_configure_size();
        ((fullscreen, maximized), (fullscreen, frame, size))
    }

    pub fn covering_after_asking_for(&mut self, index: usize) -> Option<(Covering, Covering)> {
        let area = output_area(index)?;
        let identifier = u64::try_from(index).ok()? + 1;
        self.client
            .request_fullscreen_on(&self.window, &output_name(identifier))
            .ok()?;
        let seen = await_seen(|| self.observe(), |seen| covers(seen, area));
        Some((seen.1, covering_of(area)))
    }
}
