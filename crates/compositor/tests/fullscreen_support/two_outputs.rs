use bon::Builder;
use openlde_compositor::HeadlessOutput;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestWindow, WindowRequest,
};
use openlde_window_management::{OutputRecord, Rectangle};

use super::seen::Seen;
use super::{Covering, await_seen, covering_of, covers};
use crate::output_hotplug_support::records::output;
use crate::screens_support::start_screens;
use crate::temporary_compositor::TemporaryCompositor;

pub const TITLE: &str = "Covering";
pub const SIZES: [(u32, u32); 2] = [(1280, 800), (1024, 768)];
pub const EQUAL_SIZES: [(u32, u32); 2] = [(1280, 800), (1280, 800)];
pub const UNSCALED_SCREEN: Screen = ((1366, 768), 1.0, (1366, 768));
pub const SCALED_SCREEN: Screen = ((2560, 1440), 1.25, (2048, 1152));

type CapturedSizes = (Option<HeadlessOutput>, [(u32, u32); 2]);
type Screen = ((u32, u32), f64, (u32, u32));

#[derive(Builder)]
pub struct TwoOutputs {
    pub client: TestClient,
    pub window: TestWindow,
    pub running: TemporaryCompositor,
    pub sizes: [(u32, u32); 2],
}

fn output_name(identifier: u64) -> String {
    format!("TEST-{identifier}")
}

pub fn area_in(sizes: [(u32, u32); 2], index: usize) -> Option<Rectangle> {
    let left = sizes.iter().take(index).map(|size| size.0).sum::<u32>();
    let (width, height) = sizes.get(index).copied()?;
    let area = Rectangle::builder()
        .x(i32::try_from(left).ok()?)
        .y(0)
        .width(i32::try_from(width).ok()?)
        .height(i32::try_from(height).ok()?)
        .build();
    Some(area)
}

pub fn output_area(index: usize) -> Option<Rectangle> {
    area_in(SIZES, index)
}

pub fn open_two_outputs() -> Option<TwoOutputs> {
    open_outputs(SIZES)
}

pub fn open_outputs(sizes: [(u32, u32); 2]) -> Option<TwoOutputs> {
    open_screens(sizes.map(|size| (size, 1.0, size)))
}

pub fn screen_records(screens: [Screen; 2]) -> Vec<OutputRecord> {
    (1..)
        .zip(screens)
        .map(|(identifier, (pixels, scale, _))| {
            let mut record = output(identifier, pixels);
            record.scale = scale;
            record
        })
        .collect()
}

pub fn open_screens(screens: [Screen; 2]) -> Option<TwoOutputs> {
    let sizes = screens.map(|(_, _, logical)| logical);
    open_records(screen_records(screens), sizes)
}

pub fn open_records(records: Vec<OutputRecord>, sizes: [(u32, u32); 2]) -> Option<TwoOutputs> {
    open_records_capturing(records, (None, sizes))
}

pub fn open_records_capturing(
    records: Vec<OutputRecord>,
    (capture, sizes): CapturedSizes,
) -> Option<TwoOutputs> {
    let running = start_screens("fullscreen-outputs", (Some(records), capture)).ok()?;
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
    let outputs = TwoOutputs::builder()
        .client(client)
        .window(window)
        .running(running)
        .sizes(sizes)
        .build();
    Some(outputs)
}

impl TwoOutputs {
    pub fn observe(&mut self) -> Seen {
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
        let area = area_in(self.sizes, index)?;
        let identifier = u64::try_from(index).ok()? + 1;
        self.client
            .request_fullscreen_on(&self.window, &output_name(identifier))
            .ok()?;
        let seen = await_seen(|| self.observe(), |seen| covers(seen, area));
        Some((seen.1, covering_of(area)))
    }
}
