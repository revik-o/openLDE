use bon::Builder;
use openlde_compositor::{CapturedFrame, Compositor, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestWindow, WindowRequest, runtime_directory,
};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

const BACKGROUND_COLOUR: [u8; 4] = [0, 0, 0, 255];
const CONTENT_COLOUR: [u8; 4] = [32, 96, 160, 255];
const RADIUS: i32 = 5;
const TITLE: &str = "Cornered";
const CORNER_SAMPLES: [(i32, i32); 4] = [(0, 0), (RADIUS, RADIUS), (RADIUS, 0), (0, RADIUS)];

type Samples = [Option<[u8; 4]>; 4];
type Corner = ((i32, i32), (i32, i32));
type DecoratedSamples = ([Samples; 2], [Samples; 4]);

#[derive(Builder)]
struct CornerDesktop {
    window: TestWindow,
    client: TestClient,
    running: RunningCompositor,
    _runtime_directory: TempDir,
}

fn open_desktop(preference: DecorationPreference) -> Option<CornerDesktop> {
    let runtime_directory = runtime_directory("openlde-corners-test-").ok()?;
    let running = Compositor::builder()
        .background_colour(BACKGROUND_COLOUR)
        .runtime_directory(runtime_directory.path().to_path_buf())
        .socket_name("wayland")
        .build()
        .start_headless()
        .ok()?;
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let request = WindowRequest::builder()
        .title(TITLE)
        .application_identifier("org.openlde.Corners")
        .width(200)
        .height(120)
        .colour(Colour::opaque(32, 96, 160))
        .opaque_buffer(true)
        .decoration(preference)
        .build();
    let window = client.open_window(&request).ok()?;
    Some(
        CornerDesktop::builder()
            .window(window)
            .client(client)
            .running(running)
            .runtime_directory(runtime_directory)
            .build(),
    )
}

fn corners(area: Rectangle) -> [Corner; 4] {
    let right = area.x + area.width - 1;
    let bottom = area.y + area.height - 1;
    [
        ((area.x, area.y), (1, 1)),
        ((right, area.y), (-1, 1)),
        ((area.x, bottom), (1, -1)),
        ((right, bottom), (-1, -1)),
    ]
}

fn samples(capture: &CapturedFrame, ((x, y), (right, down)): Corner) -> Samples {
    CORNER_SAMPLES.map(|(horizontal, vertical)| {
        let column = u32::try_from(x + right * horizontal).ok()?;
        let row = u32::try_from(y + down * vertical).ok()?;
        capture.pixel_at(column, row)
    })
}

fn rounded(colour: [u8; 4]) -> Samples {
    [
        Some(BACKGROUND_COLOUR),
        Some(colour),
        Some(colour),
        Some(colour),
    ]
}

fn square(colour: [u8; 4]) -> Samples {
    [Some(colour); 4]
}

fn title_bar_colour() -> [u8; 4] {
    let colour = TitleBarTokens::for_scheme(ColourScheme::DEFAULT).background();
    [colour.red(), colour.green(), colour.blue(), colour.alpha()]
}

impl CornerDesktop {
    fn frame(&self) -> Option<Rectangle> {
        self.running.window_frame(TITLE).ok()?
    }

    fn content(&self) -> Option<Rectangle> {
        let record = self.running.window_list_snapshot().ok()?.pop()?;
        self.running.window_geometry(record.identifier).ok()?
    }

    fn content_corners(&self) -> Option<[Samples; 4]> {
        let content = self.content()?;
        let capture = self.running.render_frame().ok()?;
        Some(corners(content).map(|corner| samples(&capture, corner)))
    }

    fn title_bar_corners(&self) -> Option<[Samples; 2]> {
        let [left, right, ..] = corners(self.frame()?);
        let capture = self.running.render_frame().ok()?;
        Some([left, right].map(|corner| samples(&capture, corner)))
    }

    fn decorated_corners(&self) -> Option<DecoratedSamples> {
        Some((self.title_bar_corners()?, self.content_corners()?))
    }

    fn fills_output_width(&self) -> Option<bool> {
        let frame = self.frame()?;
        let output_width = self.running.render_frame().ok()?.width();
        Some((frame.x, frame.width) == (0, output_width.cast_signed()))
    }
}

fn floating_decorated_corners() -> DecoratedSamples {
    (
        [rounded(title_bar_colour()); 2],
        [
            square(CONTENT_COLOUR),
            square(CONTENT_COLOUR),
            rounded(CONTENT_COLOUR),
            rounded(CONTENT_COLOUR),
        ],
    )
}

#[test]
fn decorated_window_bottom_corners_are_rounded() {
    let desktop =
        open_desktop(DecorationPreference::ServerSide).expect("open a server-side window");

    let seen = desktop
        .decorated_corners()
        .expect("capture the window corners");

    assert_eq!(
        seen,
        floating_decorated_corners(),
        "(title bar top corners, content corners as top left, top right, bottom left, bottom right) of a server-side window, each sampled at the outermost pixel, {RADIUS} px in along the diagonal and {RADIUS} px along both edges: the title bar and the content bottom must be rounded by {RADIUS} px, the content top square"
    );
}

#[test]
#[ignore = "T-1029: failing until implemented"]
fn maximized_window_corners_are_square() {
    let mut desktop =
        open_desktop(DecorationPreference::ServerSide).expect("open a server-side window");
    let floating = desktop
        .decorated_corners()
        .expect("capture the floating corners");

    desktop
        .client
        .request_maximize(&desktop.window)
        .expect("ask to be maximized");
    let maximized = desktop
        .decorated_corners()
        .zip(desktop.fills_output_width())
        .expect("capture the maximized corners");

    let square_corners = ([square(title_bar_colour()); 2], [square(CONTENT_COLOUR); 4]);
    assert_eq!(
        (floating, maximized),
        (floating_decorated_corners(), (square_corners, true)),
        "(corners while floating, (corners after set_maximized, frame spans the output width)): a floating window must be rounded and the same window, maximized, square at all corners"
    );
}

#[test]
fn client_side_window_is_not_clipped() {
    let drawing =
        open_desktop(DecorationPreference::ClientSide).expect("open a client-side window");
    let decorated =
        open_desktop(DecorationPreference::ServerSide).expect("open a server-side window");

    let seen = drawing
        .content_corners()
        .zip(decorated.decorated_corners())
        .expect("capture both windows");

    assert_eq!(
        seen,
        ([square(CONTENT_COLOUR); 4], floating_decorated_corners()),
        "(corners of a client-side window, corners of a server-side window as the control): the client-side window must keep all four corners it drew while the server-side one is rounded"
    );
}
