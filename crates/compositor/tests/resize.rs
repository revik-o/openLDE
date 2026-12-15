#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared cursor helpers"
)]
mod cursor_support;
mod enter_count_support;
mod resize_support;
mod temporary_compositor;
#[expect(
    dead_code,
    unused_imports,
    reason = "this test binary uses only a part of the shared title bar helpers"
)]
mod title_bar_actions_support;

use openlde_end_to_end_testing::{DecorationPreference, ResizeEdge, TestClient};
use openlde_window_management::Rectangle;

use cursor_support::{
    BEAM_COLOUR, DIAGONAL_RESIZE_COLOUR, HORIZONTAL_RESIZE_COLOUR, is_inside_fixture_theme,
    start_cursor_compositor,
};
use resize_support::{
    CONTENT, bottom_right_of, client_cursor_at, configures, cursor_at, drag_and_release,
    drag_until_configured, frame_after_commit, grown, grown_up_left, hold_client_side_window,
    limit_size, release_without_motion, request, request_resize_and_drag, right_of, settle,
    top_left_of, widened,
};
use title_bar_actions_support::{
    DRAG_DOWN, DRAG_RIGHT, content_point, dispatch_until, frame_of, start_desktop,
};

const TITLE: &str = "Resized";
const MINIMUM: (i32, i32) = (300, 200);
const MAXIMUM: (i32, i32) = (800, 600);
const STARTING: (i32, i32) = (400, 300);
const BEYOND_MINIMUM: i32 = 100;
const BEYOND_MAXIMUM: (i32, i32) = (1000, 700);
const MOVED_BEFORE_REQUEST: i32 = 100;
const CAPPED: (i32, i32) = (275, CONTENT.1);

#[test]
fn dragging_right_edge_widens_window() {
    let mut desktop = start_desktop("resize-right-edge").expect("start the compositor and connect");
    let window = desktop.open_window(TITLE).expect("open the window");
    let before = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let press = right_of(before);
    let end = (press.0 + DRAG_RIGHT, press.1);
    let wider = (CONTENT.0 + DRAG_RIGHT, CONTENT.1);
    desktop
        .press_at(press)
        .expect("press beside the right edge");
    desktop.move_pointer(end).expect("drag to the right");
    let configured = configures(&mut desktop.client, &window, wider);
    let resizing = window.is_configured_resizing();
    desktop.release_at(end).expect("release the button");
    let finished = dispatch_until(&mut desktop.client, || !window.is_configured_resizing());
    let expected = Rectangle {
        width: before.width + DRAG_RIGHT,
        ..before
    };
    let frame = frame_after_commit(&mut desktop, TITLE, expected);

    assert_eq!(
        (configured, resizing, finished, frame),
        (true, true, true, Some(expected)),
        "a drag of {DRAG_RIGHT} to the right from {press:?}, 4 pixels beside the frame {before:?}, must configure {wider:?} with the resizing state, drop that state on release and keep the left edge"
    );
}

#[test]
fn resize_respects_minimum_size() {
    let mut desktop = start_desktop("resize-limits").expect("start the compositor and connect");
    let window = desktop
        .client
        .open_window(&request(STARTING))
        .expect("open the window");
    limit_size(&mut desktop, &window, (MINIMUM, MAXIMUM)).expect("set the size limits");
    let before = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let smallest = Rectangle {
        width: MINIMUM.0,
        height: before.height - (STARTING.1 - MINIMUM.1),
        ..before
    };
    let inwards = (before.x - BEYOND_MINIMUM, before.y - BEYOND_MINIMUM);
    let outwards = (before.x + BEYOND_MAXIMUM.0, before.y + BEYOND_MAXIMUM.1);
    let drag = (bottom_right_of(before), inwards);
    let at_minimum = drag_until_configured(&mut desktop, (&window, MINIMUM), drag);
    let shrunk = frame_after_commit(&mut desktop, TITLE, smallest);
    let drag = (bottom_right_of(smallest), outwards);
    let at_maximum = drag_until_configured(&mut desktop, (&window, MAXIMUM), drag);

    assert_eq!(
        (at_minimum, shrunk, at_maximum),
        (Some(MINIMUM), Some(smallest), Some(MAXIMUM)),
        "dragging the bottom-right corner of the frame {before:?} to {inwards:?} must configure exactly the minimum {MINIMUM:?}, and then to {outwards:?} the maximum {MAXIMUM:?}"
    );
}

#[test]
fn dragging_top_left_corner_keeps_bottom_right_in_place() {
    let mut desktop = start_desktop("resize-top-left").expect("start the compositor and connect");
    let window = desktop.open_window(TITLE).expect("open the window");
    let before = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let press = top_left_of(before);
    let end = (press.0 - DRAG_RIGHT, press.1 - DRAG_DOWN);
    let larger = (CONTENT.0 + DRAG_RIGHT, CONTENT.1 + DRAG_DOWN);
    let configured = drag_until_configured(&mut desktop, (&window, larger), (press, end));
    let expected = Rectangle {
        x: before.x - DRAG_RIGHT,
        y: before.y - DRAG_DOWN,
        ..grown(before)
    };
    let frame = frame_after_commit(&mut desktop, TITLE, expected);

    assert_eq!(
        (configured, frame),
        (Some(larger), Some(expected)),
        "dragging the top-left corner of the frame {before:?} outwards by ({DRAG_RIGHT}, {DRAG_DOWN}) must configure {larger:?} and keep the right and bottom edges"
    );
}

#[test]
fn client_resize_request_needs_a_current_press_serial() {
    let mut desktop = start_desktop("resize-request").expect("start the compositor and connect");
    let client_side = DecorationPreference::ClientSide;
    let resized = desktop
        .open_decorated_window(TITLE, client_side)
        .expect("open the resized window");
    let other = desktop
        .open_decorated_window("Other", client_side)
        .expect("open the other window");
    let before = frame_of(&desktop.running, TITLE).expect("read the resized frame");
    let other_point =
        content_point(frame_of(&desktop.running, "Other").expect("read the other frame"));
    let point = content_point(before);
    let foreign = desktop
        .hold_at(&other, other_point)
        .expect("press on other");
    request_resize_and_drag(&mut desktop, (&resized, foreign), other_point)
        .expect("foreign serial");
    let after_foreign = frame_of(&desktop.running, TITLE);
    let stale = desktop
        .stale_press_serial(&resized, point)
        .expect("press, release and press again");
    request_resize_and_drag(&mut desktop, (&resized, stale), point).expect("stale serial");
    let after_stale = frame_of(&desktop.running, TITLE);
    let current = desktop.hold_at(&resized, point).expect("press and hold");
    request_resize_and_drag(&mut desktop, (&resized, current), point).expect("current serial");
    let after_current = frame_after_commit(&mut desktop, TITLE, grown(before));

    assert_eq!(
        (after_foreign, after_stale, after_current),
        (Some(before), Some(before), Some(grown(before))),
        "xdg_toplevel.resize on the window framed at {before:?} followed by a drag of ({DRAG_RIGHT}, {DRAG_DOWN}) must do nothing with another window's serial {foreign} or a released serial {stale}, and resize it with the serial {current} of the press held on it"
    );
}

#[test]
fn resize_cursor_shows_over_an_edge() {
    if !is_inside_fixture_theme("resize_cursor_shows_over_an_edge") {
        return;
    }
    let running = start_cursor_compositor("resize-cursor").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let window = client
        .open_window(&request(CONTENT))
        .expect("open the window");
    let frame = frame_of(&running, TITLE).expect("read the window frame");
    let content = content_point(frame);

    let first = client_cursor_at(&running, (&mut client, &window), content);
    let right = cursor_at(&running, right_of(frame));
    let corner = cursor_at(&running, bottom_right_of(frame));
    let back = client_cursor_at(&running, (&mut client, &window), content);

    assert_eq!(
        (first, right, corner, back),
        (
            Some(BEAM_COLOUR),
            Some(HORIZONTAL_RESIZE_COLOUR),
            Some(DIAGONAL_RESIZE_COLOUR),
            Some(BEAM_COLOUR)
        ),
        "the cursor over the content, beside the right edge, at the bottom-right corner of {frame:?} and over the content again must be the client's text cursor, ew-resize, nwse-resize and the text cursor"
    );
}

#[test]
fn client_resize_counts_motion_before_the_request() {
    let mut desktop = start_desktop("resize-late-request").expect("start the compositor");
    let (window, before, press, serial) =
        hold_client_side_window(&mut desktop, TITLE).expect("press on the window and hold");
    desktop
        .move_pointer((press.0 + MOVED_BEFORE_REQUEST, press.1))
        .expect("move before the request");
    desktop
        .client
        .request_resize((&window, serial), ResizeEdge::Right)
        .expect("request a resize");
    release_without_motion(&desktop).expect("release the button");
    let expected = widened(before, MOVED_BEFORE_REQUEST);
    let frame = frame_after_commit(&mut desktop, TITLE, expected);

    assert_eq!(
        frame,
        Some(expected),
        "a resize requested after the pointer moved {MOVED_BEFORE_REQUEST} to the right of the press, then released without motion, must widen the frame {before:?} by that travel"
    );
}

#[test]
fn second_resize_before_commit_keeps_the_first_anchor() {
    let mut desktop = start_desktop("resize-pressed-again").expect("start the compositor");
    let _window = desktop.open_window(TITLE).expect("open the window");
    let before = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let press = top_left_of(before);
    let end = (press.0 - DRAG_RIGHT, press.1 - DRAG_DOWN);
    drag_and_release(&desktop, (press, end)).expect("drag the top-left corner");
    let uncommitted = frame_of(&desktop.running, TITLE);
    drag_and_release(&desktop, (press, press)).expect("press the corner again and release");
    let expected = grown_up_left(before);
    let frame = frame_after_commit(&mut desktop, TITLE, expected);

    assert_eq!(
        (uncommitted, frame),
        (Some(before), Some(expected)),
        "pressing the top-left corner again before the client commits must leave the right and bottom edges of the frame {before:?} where they were before the first drag"
    );
}

#[test]
fn duplicate_resize_request_ends_with_the_release() {
    let mut desktop = start_desktop("resize-twice").expect("start the compositor");
    let (window, _, press, serial) =
        hold_client_side_window(&mut desktop, TITLE).expect("press on the window and hold");
    let request = (&window, serial);
    desktop
        .client
        .request_resize(request, ResizeEdge::BottomRight)
        .expect("request a resize");
    desktop
        .move_pointer((press.0 + DRAG_RIGHT, press.1 + DRAG_DOWN))
        .expect("drag");
    let larger = (CONTENT.0 + DRAG_RIGHT, CONTENT.1 + DRAG_DOWN);
    let began = configures(&mut desktop.client, &window, larger) && window.is_configured_resizing();
    desktop
        .client
        .request_resize(request, ResizeEdge::BottomRight)
        .expect("repeat the resize request");
    release_without_motion(&desktop).expect("release the button");
    let ended = dispatch_until(&mut desktop.client, || !window.is_configured_resizing());

    assert_eq!(
        (began, ended, window.latest_configure_size()),
        (true, true, Some(larger)),
        "after two resize requests with the serial {serial} and a release without motion, the last configure must keep {larger:?} and drop the resizing state"
    );
}

#[test]
fn lowered_maximum_during_a_drag_caps_the_next_configure() {
    let mut desktop = start_desktop("resize-lowered").expect("start the compositor");
    let window = desktop.open_window(TITLE).expect("open the window");
    let press = right_of(frame_of(&desktop.running, TITLE).expect("read the window frame"));
    settle(&mut desktop).expect("let the client commit");
    desktop
        .press_at(press)
        .expect("press beside the right edge");
    [20, MOVED_BEFORE_REQUEST]
        .into_iter()
        .try_for_each(|travel| desktop.move_pointer((press.0 + travel, press.1)))
        .expect("drag twice before the client draws");
    window.set_maximum_size((CAPPED.0, 0));
    settle(&mut desktop).expect("commit the lowered maximum");
    configures(&mut desktop.client, &window, CAPPED);
    let after_commit = window.latest_configure_size();
    desktop
        .move_pointer((press.0 + DRAG_RIGHT * 2, press.1))
        .expect("drag further");
    settle(&mut desktop).expect("receive the configures");
    let dragged_further = window.latest_configure_size();
    release_without_motion(&desktop).expect("release the button");
    let ended = dispatch_until(&mut desktop.client, || !window.is_configured_resizing());

    assert_eq!(
        (
            after_commit,
            dragged_further,
            ended,
            window.latest_configure_size()
        ),
        (Some(CAPPED), Some(CAPPED), true, Some(CAPPED)),
        "once the client committed a maximum of {CAPPED:?} during a drag from {press:?}, every later configure must have that size"
    );
}
