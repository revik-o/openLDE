mod client_support;
mod frame_feedback_support;
mod screens_support;
mod temporary_compositor;

use client_support::exchange_with_compositor;
use frame_feedback_support::{
    LEFT_SCREEN, drag_frame_to, frame_of, open_sized_window, open_window, present,
    start_two_screens,
};
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{TestClient, TestWindow};

const COVERED_TITLE: &str = "Covered";
const COVER_TITLE: &str = "Covering";
const COVER_SIZE: (u32, u32) = (500, 400);
const COVERED_POSITION: (i32, i32) = (300, 250);
const COVER_POSITION: (i32, i32) = (250, 150);

type TwoWindows = (TestWindow, TestWindow);

fn covered_window_on_the_left_screen(
    running: &RunningCompositor,
    client: &mut TestClient,
) -> Result<TwoWindows, CompositorError> {
    let unavailable = |_| CompositorError::Unavailable;
    let covered = open_window(client, COVERED_TITLE).map_err(unavailable)?;
    drag_frame_to(running, COVERED_TITLE, COVERED_POSITION)?;
    let cover = open_sized_window(client, COVER_TITLE, COVER_SIZE).map_err(unavailable)?;
    drag_frame_to(running, COVER_TITLE, COVER_POSITION)?;
    let below = frame_of(running, COVERED_TITLE)?;
    let above = frame_of(running, COVER_TITLE)?;
    let hidden = above.x <= below.x
        && above.y <= below.y
        && above.x + above.width >= below.x + below.width
        && above.y + above.height >= below.y + below.height;
    hidden
        .then_some((covered, cover))
        .ok_or(CompositorError::Unavailable)
}

#[test]
fn covered_window_gets_frame_callbacks_while_another_screen_has_not_presented() {
    let running = start_two_screens("callbacks-fallback").expect("start two screens");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let (covered, _cover) = covered_window_on_the_left_screen(&running, &mut client)
        .expect("fully cover a window on the left screen");
    covered.request_frame_callback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commit");

    present(&running, &mut client, LEFT_SCREEN).expect("present the left screen");

    assert!(
        covered.frame_callback_done(),
        "a covered window must keep its frame callbacks at the pace of its own screen while the right screen has not presented"
    );
}
