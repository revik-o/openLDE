use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestWindow, WindowRequest,
};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

mod background_support;
mod corner_overlap_support;
mod title_bar_corner_support;

use background_support::start_on_background;
use corner_overlap_support::{
    maximized_corner_reception, open_corner_overlap, open_corner_overlap_behind_a_third_window,
};
use title_bar_corner_support::{Samples, corners, sample_corner, transparency_and_passes};

const BACKGROUND_COLOUR: [u8; 4] = [0, 0, 0, 255];
const CONTENT_COLOUR: [u8; 4] = [32, 96, 160, 255];
const RADIUS: i32 = 5;
const TITLE: &str = "Cornered";
const CORNER_SAMPLES: [(i32, i32); 4] = [(0, 0), (RADIUS, RADIUS), (RADIUS, 0), (0, RADIUS)];

type DecoratedSamples = ([Samples; 2], [Samples; 4]);

#[derive(Builder)]
struct CornerDesktop {
    window: TestWindow,
    client: TestClient,
    running: RunningCompositor,
    _runtime_directory: TempDir,
}

fn open_desktop(preference: DecorationPreference) -> Option<CornerDesktop> {
    let (mut client, running, runtime_directory) =
        start_on_background("openlde-corners-test-", BACKGROUND_COLOUR)?;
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
        Some(corners(content).map(|corner| sample_corner(&capture, corner, CORNER_SAMPLES)))
    }

    fn title_bar_corners(&self) -> Option<[Samples; 2]> {
        let [left, right, ..] = corners(self.frame()?);
        let capture = self.running.render_frame().ok()?;
        Some([left, right].map(|corner| sample_corner(&capture, corner, CORNER_SAMPLES)))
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
fn maximized_window_corner_pixels_take_the_pointer() {
    let (seen, expected) = maximized_corner_reception().expect("maximize overlapping windows");

    assert_eq!(
        seen, expected,
        "(events of (lower, upper) pointing at both bottom output corners with both windows maximized, (events, titles bottom to top) clicking the top-left output corner of a maximized window under a floating one): each corner pixel must belong to the topmost maximized window there"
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

#[test]
fn pointer_over_a_clipped_corner_reaches_the_window_below() {
    let mut overlap = open_corner_overlap().expect("map two overlapping server-side windows");
    assert!(
        overlap.upper_corner_lies_over_lower_content(RADIUS),
        "the test needs the upper window's bottom-left corner over the lower window's content"
    );

    let received = overlap
        .point_in_from_upper_corner(0)
        .expect("move the pointer onto the corner pixel");

    assert_eq!(
        received,
        overlap.entering_lower(0),
        "pointer events of (lower window, upper window) with the pointer on the upper window's outermost bottom-left corner pixel: that pixel is clipped away, so the lower window must be entered and the upper one not"
    );
}

#[test]
fn pointer_just_inside_the_curve_still_reaches_the_window() {
    let mut inside = open_corner_overlap().expect("map two overlapping server-side windows");
    let mut outside = open_corner_overlap().expect("map the same two windows as the control");

    let received = inside
        .point_in_from_upper_corner(RADIUS)
        .zip(outside.point_in_from_upper_corner(0))
        .expect("move the pointer near and onto the corner");

    assert_eq!(
        received,
        (inside.entering_upper(RADIUS), outside.entering_lower(0)),
        "pointer events of (lower window, upper window), {RADIUS} px in along the diagonal from the upper window's bottom-left corner and, as the control, on the corner pixel itself: inside the curve the upper window must be entered while the clipped pixel belongs to the lower one"
    );
}

#[test]
fn pointer_over_a_title_bar_corner_reaches_the_window_below() {
    let mut overlap =
        open_corner_overlap_behind_a_third_window().expect("map three server-side windows");
    let corner = overlap
        .title_bar_corner_pixel(0)
        .expect("find the upper title bar");
    assert!(
        overlap.lies_over_lower_content(corner),
        "the test needs the upper window's title bar corner over the lower window's content"
    );

    let seen = overlap.click_at(corner).expect("click the corner pixel");

    let lower_raised = ["Above", "Front", "Beneath"].map(str::to_owned).to_vec();
    assert_eq!(
        seen,
        (overlap.entering_lower_at(corner), lower_raised),
        "(pointer events of (lower window, upper window), titles bottom to top after a click) on the outermost top-left pixel of the upper title bar: that pixel is transparent, so the lower window must be entered and raised, and the upper one not"
    );
}

#[test]
fn a_partly_covered_pixel_on_the_curve_belongs_to_the_window() {
    let mut bottom = open_corner_overlap().expect("map two server-side windows");
    let mut title_bar =
        open_corner_overlap_behind_a_third_window().expect("map three server-side windows");
    let mut control = open_corner_overlap().expect("map two windows as the control");
    let bottom_pixel = bottom.bottom_corner_pixel(1);
    let (title_bar_pixel, clipped_pixel) = title_bar
        .title_bar_corner_pixel(1)
        .zip(control.title_bar_corner_pixel(0))
        .expect("find the upper title bars");

    let seen = (
        bottom.point_at(bottom_pixel),
        title_bar.click_at(title_bar_pixel),
        control.point_at(clipped_pixel),
    );

    let upper_raised = ["Beneath", "Front", "Above"].map(str::to_owned).to_vec();
    assert_eq!(
        seen,
        (
            Some(bottom.entering_upper_at(bottom_pixel)),
            Some(([Vec::new(), Vec::new()], upper_raised)),
            Some(control.entering_lower_at(clipped_pixel)),
        ),
        "(events on the partly covered pixel one in from the upper content's bottom-left corner, (events, titles after a click) on the partly covered pixel one in from the upper title bar's top-left corner, events on the uncovered outermost title bar pixel as the control): partly covered pixels belong to the upper window, the uncovered one to the window below"
    );
}

#[test]
fn title_bar_painter_and_corner_mask_agree_on_transparent_pixels() {
    let desktop =
        open_desktop(DecorationPreference::ServerSide).expect("open a server-side window");

    let (transparent, passed_through) = transparency_and_passes(&desktop.running, TITLE, RADIUS)
        .expect("paint the title bar and probe its top corners");

    assert_eq!(
        (transparent.is_empty(), passed_through),
        (false, transparent),
        "(the painter left no corner pixel transparent, top corner pixels of the title bar on which a press does not drag the window, as the corner mask's coverage is 0 there) against the pixels the painter leaves fully transparent"
    );
}
