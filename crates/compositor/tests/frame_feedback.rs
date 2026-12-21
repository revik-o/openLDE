mod client_support;
mod screens_support;
mod temporary_compositor;

use client_support::exchange_with_compositor;
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, PresentationFeedback, TestClient, TestClientError, TestWindow,
    WindowRequest,
};
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};
use screens_support::start_with_outputs;
use temporary_compositor::TemporaryCompositor;

const SCREEN_WIDTH: i32 = 1280;
const LEFT_SCREEN: u64 = 1;
const RIGHT_SCREEN: u64 = 2;
const LEFT_TITLE: &str = "Staying";
const RIGHT_TITLE: &str = "Dragged";
const LEFT_BUTTON: u32 = 0x110;
const GRIP: (i32, i32) = (20, 14);
const STRADDLING_TITLE: &str = "Straddling";
const COVER_TITLE: &str = "Covering";
const STRADDLING_WIDTH: i32 = 200;
const WIDTH_ON_LEFT: i32 = 150;
const COVER_SIZE: (u32, u32) = (400, 300);
const COVER_OVERHANG: i32 = 10;

type TwoWindows = (TestWindow, TestWindow);

fn screen(identifier: u64, name: &str, refresh_millihertz: u32) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(name)
        .pixel_width(SCREEN_WIDTH.unsigned_abs())
        .pixel_height(720)
        .refresh_millihertz(refresh_millihertz)
        .scale(1.0)
        .build()
}

fn start_two_screens(name: &str) -> Result<TemporaryCompositor, CompositorError> {
    let screens = vec![
        screen(LEFT_SCREEN, "LEFT-1", 60_000),
        screen(RIGHT_SCREEN, "RIGHT-1", 144_000),
    ];
    start_with_outputs(name, screens)
}

fn open_window(client: &mut TestClient, title: &str) -> Result<TestWindow, TestClientError> {
    open_sized_window(client, title, (200, 100))
}

fn open_sized_window(
    client: &mut TestClient,
    title: &str,
    (width, height): (u32, u32),
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Screens")
        .width(width)
        .height(height)
        .colour(Colour::opaque(40, 80, 120))
        .opaque_buffer(true)
        .decoration(DecorationPreference::ServerSide)
        .build();
    client.open_window(&request)
}

fn frame_of(running: &RunningCompositor, title: &str) -> Result<Rectangle, CompositorError> {
    running
        .window_frame(title)?
        .ok_or(CompositorError::Unavailable)
}

fn drag_to_right_screen(running: &RunningCompositor, title: &str) -> Result<(), CompositorError> {
    let frame = frame_of(running, title)?;
    drag_frame_to(running, title, (frame.x + SCREEN_WIDTH, frame.y))
}

fn drag_frame_to(
    running: &RunningCompositor,
    title: &str,
    (left, top): (i32, i32),
) -> Result<(), CompositorError> {
    let frame = frame_of(running, title)?;
    let (x, y) = (frame.x + GRIP.0, frame.y + GRIP.1);
    running.move_pointer_to(f64::from(x), f64::from(y))?;
    running.press_pointer_button(LEFT_BUTTON)?;
    running.move_pointer_to(f64::from(left + GRIP.0), f64::from(top + GRIP.1))?;
    running.release_pointer_button(LEFT_BUTTON)
}

fn straddling_window_with_its_left_part_covered(
    running: &RunningCompositor,
    client: &mut TestClient,
) -> Result<TwoWindows, CompositorError> {
    let unavailable = |_| CompositorError::Unavailable;
    let straddling = open_window(client, STRADDLING_TITLE).map_err(unavailable)?;
    let target = (SCREEN_WIDTH - WIDTH_ON_LEFT, 200);
    drag_frame_to(running, STRADDLING_TITLE, target)?;
    let cover = open_sized_window(client, COVER_TITLE, COVER_SIZE).map_err(unavailable)?;
    let cover_left = SCREEN_WIDTH + COVER_OVERHANG - COVER_SIZE.0.cast_signed();
    drag_frame_to(running, COVER_TITLE, (cover_left, 100))?;
    let below = frame_of(running, STRADDLING_TITLE)?;
    let above = frame_of(running, COVER_TITLE)?;
    let straddles = below.x == target.0 && below.width == STRADDLING_WIDTH;
    let covered = above.x <= below.x
        && (SCREEN_WIDTH..below.x + below.width).contains(&(above.x + above.width))
        && above.y < below.y
        && above.y + above.height > below.y + below.height;
    (straddles && covered)
        .then_some((straddling, cover))
        .ok_or(CompositorError::Unavailable)
}

fn one_window_per_screen(
    running: &RunningCompositor,
    client: &mut TestClient,
) -> Result<TwoWindows, CompositorError> {
    let mut open = |title| open_window(client, title).map_err(|_| CompositorError::Unavailable);
    let windows = (open(LEFT_TITLE)?, open(RIGHT_TITLE)?);
    drag_to_right_screen(running, RIGHT_TITLE)?;
    let left = frame_of(running, LEFT_TITLE)?;
    let right = frame_of(running, RIGHT_TITLE)?;
    let apart = left.x + left.width <= SCREEN_WIDTH && right.x >= SCREEN_WIDTH;
    apart.then_some(windows).ok_or(CompositorError::Unavailable)
}

fn present(
    running: &RunningCompositor,
    client: &mut TestClient,
    identifier: u64,
) -> Result<(), CompositorError> {
    running.present_output(OutputIdentifier::new(identifier))?;
    exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)
}

#[test]
fn callbacks_follow_the_output_a_window_is_on() {
    let running = start_two_screens("callbacks-per-output").expect("start two screens");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let (left, right) =
        one_window_per_screen(&running, &mut client).expect("put one window on each screen");
    left.request_frame_callback();
    right.request_frame_callback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commits");

    present(&running, &mut client, RIGHT_SCREEN).expect("present the right screen");
    let after_right_screen = (left.frame_callback_done(), right.frame_callback_done());
    present(&running, &mut client, LEFT_SCREEN).expect("present the left screen");

    assert_eq!(
        after_right_screen,
        (false, true),
        "(left, right) callbacks done after a frame of the right screen only"
    );
    assert!(
        left.frame_callback_done(),
        "the window on the left screen got no callback from that screen's frame"
    );
}

#[test]
fn presentation_feedback_reports_the_refresh_of_the_presenting_output() {
    let running = start_two_screens("feedback-per-output").expect("start two screens");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let (left, right) =
        one_window_per_screen(&running, &mut client).expect("put one window on each screen");
    left.request_presentation_feedback();
    right.request_presentation_feedback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commits");

    present(&running, &mut client, RIGHT_SCREEN).expect("present the right screen");

    let feedback = right.presentation_feedback();
    assert!(
        matches!(
            feedback,
            Some(PresentationFeedback::Presented {
                refresh_nanoseconds: 6_944_444..=6_944_445
            })
        ),
        "a frame of the 144 Hz screen must report its refresh, got {feedback:?}"
    );
    assert_eq!(
        left.presentation_feedback(),
        None,
        "the window on the other screen was not presented by this frame"
    );
}

#[test]
fn feedback_comes_from_the_screen_showing_a_window_whose_larger_side_is_covered() {
    let running = start_two_screens("feedback-covered-side").expect("start two screens");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let (straddling, _cover) = straddling_window_with_its_left_part_covered(&running, &mut client)
        .expect("straddle both screens and cover the side on the left screen");
    straddling.request_presentation_feedback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commits");

    present(&running, &mut client, LEFT_SCREEN).expect("present the left screen");
    let after_covered_screen = straddling.presentation_feedback();
    present(&running, &mut client, RIGHT_SCREEN).expect("present the right screen");

    assert_eq!(
        after_covered_screen, None,
        "the screen on which the window is covered did not show it"
    );
    let feedback = straddling.presentation_feedback();
    assert!(
        matches!(
            feedback,
            Some(PresentationFeedback::Presented {
                refresh_nanoseconds: 6_944_444..=6_944_445
            })
        ),
        "the 144 Hz screen shows the window, so its frame must report it, got {feedback:?}"
    );
}

#[test]
fn frame_callbacks_come_from_the_screen_showing_a_window_whose_larger_side_is_covered() {
    let running = start_two_screens("callbacks-covered-side").expect("start two screens");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let (straddling, _cover) = straddling_window_with_its_left_part_covered(&running, &mut client)
        .expect("straddle both screens and cover the side on the left screen");
    straddling.request_frame_callback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commits");

    present(&running, &mut client, LEFT_SCREEN).expect("present the left screen");
    let after_covered_screen = straddling.frame_callback_done();
    present(&running, &mut client, RIGHT_SCREEN).expect("present the right screen");

    assert!(
        !after_covered_screen,
        "the screen on which the window is covered must not complete its callback"
    );
    assert!(
        straddling.frame_callback_done(),
        "the screen showing the window must complete its callback"
    );
}
