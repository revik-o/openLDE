use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, PointerEvent, TestClient, TestWindow, WindowRequest,
};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

use crate::background_support::start_on_background;

const LEFT_BUTTON: u32 = 0x110;

type Events = [Vec<PointerEvent>; 2];
type Pixel = (i32, i32);
type MaximizedReception = (Events, Option<(Events, Vec<String>)>);

#[derive(Builder)]
pub struct CornerOverlap {
    client: TestClient,
    windows: [TestWindow; 2],
    contents: [Rectangle; 2],
    running: RunningCompositor,
    #[builder(skip)]
    front: Option<TestWindow>,
    _runtime_directory: TempDir,
}

fn open_decorated(
    client: &mut TestClient,
    (title, width, height): (&str, u32, u32),
) -> Option<TestWindow> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Overlapping")
        .width(width)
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
    let lower = open_decorated(&mut client, ("Beneath", 200, 160))?;
    let upper = open_decorated(&mut client, ("Above", 200, 60))?;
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

pub fn open_corner_overlap_behind_a_third_window() -> Option<CornerOverlap> {
    let mut overlap = open_corner_overlap()?;
    overlap.front = Some(open_decorated(&mut overlap.client, ("Front", 60, 20))?);
    Some(overlap)
}

pub fn maximized_corner_reception() -> Option<(MaximizedReception, MaximizedReception)> {
    let mut stacked = open_corner_overlap()?;
    stacked.maximize("Beneath")?;
    stacked.maximize("Above")?;
    let mut behind = open_corner_overlap()?;
    behind.maximize("Beneath")?;
    let capture = stacked.running.render_frame().ok()?;
    let right = capture.width().cast_signed() - 1;
    let bottom = capture.height().cast_signed() - 1;
    stacked.point_at((0, bottom))?;
    let seen = (stacked.point_at((right, bottom))?, behind.click_at((0, 0)));
    Some((seen, maximized_corner_expectation((right, bottom))))
}

fn maximized_corner_expectation((right, bottom): Pixel) -> MaximizedReception {
    let bar_height = TitleBarTokens::for_scheme(ColourScheme::DEFAULT).height();
    let inside = f64::from(bottom - bar_height.cast_signed());
    let entered = vec![
        PointerEvent::Enter { x: 0.0, y: inside },
        PointerEvent::Motion {
            x: f64::from(right),
            y: inside,
        },
    ];
    let raised = ["Above", "Beneath"].map(str::to_owned).to_vec();
    (
        [Vec::new(), entered],
        Some(([Vec::new(), Vec::new()], raised)),
    )
}

impl CornerOverlap {
    fn maximize(&mut self, title: &str) -> Option<()> {
        self.running.maximize_window(title).ok()?;
        self.client.global_interfaces().ok()?;
        self.client.dispatch_pending().ok()?;
        self.client.global_interfaces().ok().map(drop)
    }

    pub fn bottom_corner_pixel(&self, inset: i32) -> Pixel {
        let [_, upper] = self.contents;
        (upper.x + inset, upper.y + upper.height - 1 - inset)
    }

    pub fn title_bar_corner_pixel(&self, inset: i32) -> Option<Pixel> {
        let frame = self.running.window_frame("Above").ok()??;
        Some((frame.x + inset, frame.y + inset))
    }

    pub fn lies_over_lower_content(&self, (x, y): Pixel) -> bool {
        let [lower, _] = self.contents;
        (lower.x..lower.x + lower.width).contains(&x)
            && (lower.y..lower.y + lower.height).contains(&y)
    }

    pub fn upper_corner_lies_over_lower_content(&self, inset: i32) -> bool {
        [0, inset]
            .into_iter()
            .all(|inward| self.lies_over_lower_content(self.bottom_corner_pixel(inward)))
    }

    pub fn point_at(&mut self, (x, y): Pixel) -> Option<Events> {
        self.running
            .move_pointer_to(f64::from(x), f64::from(y))
            .ok()?;
        self.client.global_interfaces().ok()?;
        self.client.dispatch_pending().ok()?;
        Some(self.windows.each_ref().map(TestWindow::pointer_events))
    }

    pub fn click_at(&mut self, pixel: Pixel) -> Option<(Events, Vec<String>)> {
        let entered = self.point_at(pixel)?;
        self.running.press_pointer_button(LEFT_BUTTON).ok()?;
        self.running.release_pointer_button(LEFT_BUTTON).ok()?;
        let titles = self
            .running
            .window_list_snapshot()
            .ok()?
            .into_iter()
            .map(|record| record.title)
            .collect();
        Some((entered, titles))
    }

    pub fn point_in_from_upper_corner(&mut self, inset: i32) -> Option<Events> {
        self.point_at(self.bottom_corner_pixel(inset))
    }

    pub fn entering_lower_at(&self, pixel: Pixel) -> Events {
        let [lower, _] = self.contents;
        [enter_at(lower, pixel), Vec::new()]
    }

    pub fn entering_upper_at(&self, pixel: Pixel) -> Events {
        let [_, upper] = self.contents;
        [Vec::new(), enter_at(upper, pixel)]
    }

    pub fn entering_lower(&self, inset: i32) -> Events {
        self.entering_lower_at(self.bottom_corner_pixel(inset))
    }

    pub fn entering_upper(&self, inset: i32) -> Events {
        self.entering_upper_at(self.bottom_corner_pixel(inset))
    }
}

fn enter_at(content: Rectangle, (x, y): Pixel) -> Vec<PointerEvent> {
    vec![PointerEvent::Enter {
        x: f64::from(x - content.x),
        y: f64::from(y - content.y),
    }]
}
