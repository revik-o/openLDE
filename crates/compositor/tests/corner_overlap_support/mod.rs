use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, PointerEvent, TestClient, TestWindow, WindowRequest,
};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

use crate::background_support::start_on_background;

#[derive(Builder)]
pub struct CornerOverlap {
    client: TestClient,
    windows: [TestWindow; 2],
    contents: [Rectangle; 2],
    running: RunningCompositor,
    _runtime_directory: TempDir,
}

fn open_decorated(client: &mut TestClient, (title, height): (&str, u32)) -> Option<TestWindow> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Overlapping")
        .width(200)
        .height(height)
        .colour(Colour::opaque(90, 60, 30))
        .decoration(DecorationPreference::ServerSide)
        .build();
    client.open_window(&request).ok()
}

fn contents_bottom_to_top(running: &RunningCompositor) -> Option<[Rectangle; 2]> {
    let areas = running
        .window_list_snapshot()
        .ok()?
        .into_iter()
        .map(|record| running.window_geometry(record.identifier).ok()?)
        .collect::<Option<Vec<_>>>()?;
    areas.try_into().ok()
}

pub fn open_corner_overlap() -> Option<CornerOverlap> {
    let (mut client, running, runtime_directory) =
        start_on_background("openlde-corner-overlap-test-", [0, 0, 0, 255])?;
    let lower = open_decorated(&mut client, ("Beneath", 160))?;
    let upper = open_decorated(&mut client, ("Above", 60))?;
    let contents = contents_bottom_to_top(&running)?;
    let overlap = CornerOverlap::builder()
        .client(client)
        .windows([lower, upper])
        .contents(contents)
        .running(running)
        .runtime_directory(runtime_directory)
        .build();
    Some(overlap)
}

impl CornerOverlap {
    fn pixel_in_from_upper_corner(&self, inset: i32) -> (i32, i32) {
        let [_, upper] = self.contents;
        (upper.x + inset, upper.y + upper.height - 1 - inset)
    }

    pub fn upper_corner_lies_over_lower_content(&self, inset: i32) -> bool {
        let [lower, _] = self.contents;
        [0, inset].into_iter().all(|inward| {
            let (x, y) = self.pixel_in_from_upper_corner(inward);
            (lower.x..lower.x + lower.width).contains(&x)
                && (lower.y..lower.y + lower.height).contains(&y)
        })
    }

    pub fn point_in_from_upper_corner(&mut self, inset: i32) -> Option<[Vec<PointerEvent>; 2]> {
        let (x, y) = self.pixel_in_from_upper_corner(inset);
        self.running
            .move_pointer_to(f64::from(x), f64::from(y))
            .ok()?;
        self.client.global_interfaces().ok()?;
        self.client.dispatch_pending().ok()?;
        Some(self.windows.each_ref().map(TestWindow::pointer_events))
    }

    fn enter_at(&self, content: Rectangle, inset: i32) -> Vec<PointerEvent> {
        let (x, y) = self.pixel_in_from_upper_corner(inset);
        vec![PointerEvent::Enter {
            x: f64::from(x - content.x),
            y: f64::from(y - content.y),
        }]
    }

    pub fn entering_lower(&self, inset: i32) -> [Vec<PointerEvent>; 2] {
        let [lower, _] = self.contents;
        [self.enter_at(lower, inset), Vec::new()]
    }

    pub fn entering_upper(&self, inset: i32) -> [Vec<PointerEvent>; 2] {
        let [_, upper] = self.contents;
        [Vec::new(), self.enter_at(upper, inset)]
    }
}
