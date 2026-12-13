mod title_bar_actions_support;

use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_window_management::Rectangle;

use title_bar_actions_support::{
    DRAG_DOWN, DRAG_RIGHT, RIGHT_BUTTON, TYPED, TitleBarDesktop, bounded_pixels,
    button_event_count, close_button_bounds, close_button_centre, close_hover_count, colours_at,
    content_point, dispatch_until, drag_area_point, frame_of, holds_pointer, is_lit,
    lower_right_inside, point_beside, poll_until, settled_close_hover, shifted, start_desktop,
    titles_bottom_to_top,
};

const RESTING_WIDTH: u32 = 200;
const RESTING_HEIGHT: u32 = 120;
const GROWTH: u32 = 120;

fn is_listed(running: &RunningCompositor, title: &str) -> bool {
    titles_bottom_to_top(running)
        .iter()
        .any(|listed| listed == title)
}

fn covers(frame: Rectangle, (x, y): (i32, i32)) -> bool {
    (frame.x..frame.x + frame.width).contains(&x) && (frame.y..frame.y + frame.height).contains(&y)
}

fn drag_from(desktop: &TitleBarDesktop, point: (i32, i32)) -> Result<(), CompositorError> {
    desktop.press_at(point)?;
    desktop.drag_held_from(point)
}

#[test]
fn close_button_sends_close_event() {
    let mut desktop = start_desktop("title-bar-close").expect("start the compositor and connect");
    let window = desktop.open_window("Closing").expect("open the window");
    let frame = frame_of(&desktop.running, "Closing").expect("read the window frame");
    let close = close_button_centre(frame).expect("locate the close button");

    desktop.press_at(close).expect("press on the close button");
    desktop
        .release_at(point_beside(frame))
        .expect("release beside the window");
    desktop
        .click_at(content_point(frame))
        .expect("click the content");
    let witnessed = dispatch_until(&mut desktop.client, || button_event_count(&window) >= 2);
    let closed_after_release_beside = window.close_requested();
    desktop.click_at(close).expect("click the close button");
    dispatch_until(&mut desktop.client, || window.close_requested());
    let closed_after_click = window.close_requested();
    let listed_after_close = is_listed(&desktop.running, "Closing");
    drop(window);
    let running = &desktop.running;
    dispatch_until(&mut desktop.client, || !is_listed(running, "Closing"));

    assert_eq!(
        (
            witnessed,
            closed_after_release_beside,
            closed_after_click,
            listed_after_close,
            is_listed(&desktop.running, "Closing"),
        ),
        (true, false, true, true, false),
        "for the window framed at {frame:?}: a click on its content must reach the client, a press on the close button at {close:?} released beside the window must not send xdg_toplevel.close, a press and release on it must send it, and the window must stay listed until its client destroys it"
    );
}

#[test]
fn dragging_title_bar_moves_window() {
    let mut desktop = start_desktop("title-bar-drag").expect("start the compositor and connect");
    let lower = desktop.open_window("Lower").expect("open the lower window");
    let upper = desktop.open_window("Upper").expect("open the upper window");
    let before = frame_of(&desktop.running, "Lower").expect("read the lower frame");
    let upper_frame = frame_of(&desktop.running, "Upper").expect("read the upper frame");
    let grab = drag_area_point(before);
    assert!(
        !covers(upper_frame, grab),
        "the test needs the lower window's drag area at {grab:?} outside the upper frame {upper_frame:?}"
    );

    drag_from(&desktop, grab).expect("press on the drag area, move and release");
    let moved = poll_until(
        || frame_of(&desktop.running, "Lower"),
        |frame| *frame != before,
    );
    desktop.type_key(&lower).expect("type a key");

    assert_eq!(
        (
            moved,
            button_event_count(&lower),
            titles_bottom_to_top(&desktop.running),
            lower.received_keys(),
            upper.received_keys(),
        ),
        (
            Some(shifted(before)),
            0,
            vec!["Upper".to_owned(), "Lower".to_owned()],
            TYPED.to_vec(),
            Vec::new(),
        ),
        "a press on the drag area of the lower window framed at {before:?}, a motion by ({DRAG_RIGHT}, {DRAG_DOWN}) and a release must move its frame by exactly that, send its client no button events, raise it to the top and give it the keyboard"
    );
}

#[test]
fn hovered_button_is_repainted() {
    let mut desktop = start_desktop("title-bar-hover").expect("start the compositor and connect");
    let _window = desktop.open_window("Hovered").expect("open the window");
    let frame = frame_of(&desktop.running, "Hovered").expect("read the window frame");
    let bounds = close_button_bounds(frame).expect("locate the close button");
    let pixels = bounded_pixels(bounds);
    let running = &desktop.running;

    desktop
        .move_pointer(point_beside(frame))
        .expect("move beside the window");
    let before = colours_at(running, &pixels).expect("render before hovering");
    desktop
        .move_pointer(lower_right_inside(bounds))
        .expect("move over the close button");
    let hovered = poll_until(
        || colours_at(running, &pixels),
        |colours| close_hover_count(colours) > pixels.len() / 4,
    );
    desktop
        .move_pointer(point_beside(frame))
        .expect("move off the button");
    let after = poll_until(
        || colours_at(running, &pixels),
        |colours| *colours == before,
    );

    let hovered_count = hovered.as_deref().map_or(0, close_hover_count);
    assert!(
        close_hover_count(&before) == 0
            && hovered_count > pixels.len() / 4
            && after.as_ref() == Some(&before),
        "the close button at {bounds:?} must show no close hover colour before hovering ({} pixels), the close hover colour on more than a quarter of its {} pixels while hovered ({hovered_count}), and its first pixels again after the pointer leaves (restored: {})",
        close_hover_count(&before),
        pixels.len(),
        after.as_ref() == Some(&before)
    );
}

#[test]
fn hover_follows_a_window_that_moves_under_a_resting_pointer() {
    let mut desktop = start_desktop("title-bar-resting").expect("start the compositor and connect");
    let window = desktop.open_window("Resting").expect("open the window");
    let resting = frame_of(&desktop.running, "Resting").expect("read the window frame");
    let pointer = close_button_centre(resting).expect("locate the close button");

    desktop
        .move_pointer(pointer)
        .expect("rest the pointer on the close button");
    let at_rest = settled_close_hover(&desktop.running, resting, true);
    desktop
        .client
        .commit_window_size(&window, (RESTING_WIDTH + GROWTH, RESTING_HEIGHT))
        .expect("grow the window so its close button moves away from the pointer");
    let grown = frame_of(&desktop.running, "Resting").expect("read the grown frame");
    let moved_away = settled_close_hover(&desktop.running, grown, false);
    desktop
        .client
        .commit_window_size(&window, (RESTING_WIDTH, RESTING_HEIGHT))
        .expect("shrink the window so its close button returns under the pointer");
    let returned = settled_close_hover(&desktop.running, resting, true);

    let lit = |settled: Option<(usize, usize)>| settled.map(|(count, total)| is_lit(count, total));
    assert_eq!(
        (
            lit(at_rest),
            moved_away.map(|(count, _)| count),
            lit(returned)
        ),
        (Some(true), Some(0), Some(true)),
        "with the pointer resting at {pointer:?}, the close button of the window framed at {resting:?} must be lit ({at_rest:?} as hover and total pixels), must lose the close hover colour once the window grows to {grown:?} and moves its close button away from the pointer ({moved_away:?}), and must be lit again once it shrinks back ({returned:?}), all without pointer motion"
    );
}

#[test]
fn only_the_pressing_button_releases_the_close_button() {
    let mut desktop = start_desktop("title-bar-buttons").expect("start the compositor and connect");
    let window = desktop.open_window("Pressed").expect("open the window");
    let frame = frame_of(&desktop.running, "Pressed").expect("read the window frame");
    let close = close_button_centre(frame).expect("locate the close button");

    desktop
        .press_at(close)
        .expect("press the left button on the close button");
    desktop
        .running
        .press_pointer_button(RIGHT_BUTTON)
        .expect("press the right button");
    desktop
        .running
        .release_pointer_button(RIGHT_BUTTON)
        .expect("release the right button");
    let closed_by_second_button = dispatch_until(&mut desktop.client, || window.close_requested());
    desktop
        .release_at(close)
        .expect("release the left button on the close button");
    let closed_by_pressing_button =
        dispatch_until(&mut desktop.client, || window.close_requested());

    assert_eq!(
        (closed_by_second_button, closed_by_pressing_button),
        (false, true),
        "with the left button held on the close button at {close:?}, a right click there must not send xdg_toplevel.close (sent: {closed_by_second_button}), and releasing the left button there must send it (sent: {closed_by_pressing_button})"
    );
}

#[test]
fn move_request_needs_a_current_press_serial() {
    let mut desktop =
        start_desktop("title-bar-move-request").expect("start the compositor and connect");
    let moving = desktop
        .open_window("Moving")
        .expect("open the moving window");
    let other = desktop.open_window("Other").expect("open the other window");
    let before = frame_of(&desktop.running, "Moving").expect("read the moving frame");
    let other_point =
        content_point(frame_of(&desktop.running, "Other").expect("read the other frame"));
    let moving_point = content_point(before);

    let foreign = desktop
        .hold_at(&other, other_point)
        .expect("press on the other window");
    desktop
        .request_move_and_drag((&moving, foreign), other_point)
        .expect("request a move with the other window's serial and drag");
    let after_foreign = frame_of(&desktop.running, "Moving");
    let stale = desktop
        .stale_press_serial(&moving, moving_point)
        .expect("press, release and press again on the moving window");
    desktop
        .request_move_and_drag((&moving, stale), moving_point)
        .expect("request a move with the stale serial and drag");
    let after_stale = frame_of(&desktop.running, "Moving");
    let current = desktop
        .hold_at(&moving, moving_point)
        .expect("press and hold on the moving window");
    desktop
        .request_move_and_drag((&moving, current), moving_point)
        .expect("request a move with the current serial and drag");
    let after_current = poll_until(
        || frame_of(&desktop.running, "Moving"),
        |frame| *frame == shifted(before),
    );

    assert_eq!(
        (after_foreign, after_stale, after_current),
        (Some(before), Some(before), Some(shifted(before))),
        "xdg_toplevel.move on the window framed at {before:?} followed by a drag of ({DRAG_RIGHT}, {DRAG_DOWN}) must leave it in place with another window's press serial {foreign} or a released press serial {stale}, and move it by the drag with the serial {current} of the press still held on it"
    );
}

#[test]
fn window_opening_and_closing_under_a_resting_pointer_takes_and_returns_it() {
    let mut desktop =
        start_desktop("title-bar-covering").expect("start the compositor and connect");
    let below = desktop.open_window("Below").expect("open the lower window");
    let centred = frame_of(&desktop.running, "Below").expect("read the lower frame");
    let pointer = close_button_centre(centred).expect("locate the next window's close button");
    let grab = drag_area_point(centred);
    desktop.press_at(grab).expect("press on the drag area");
    desktop
        .release_at((grab.0 + 100, grab.1 - 60))
        .expect("drag the window so that its content covers the point");
    desktop.move_pointer(pointer).expect("rest the pointer");
    let entered = dispatch_until(&mut desktop.client, || holds_pointer(&below));

    let above = desktop.open_window("Above").expect("open the upper window");
    let frame = frame_of(&desktop.running, "Above").expect("read the upper frame");
    let lit = settled_close_hover(&desktop.running, frame, true);
    let left = dispatch_until(&mut desktop.client, || !holds_pointer(&below));
    drop(above);
    let running = &desktop.running;
    let closed = dispatch_until(&mut desktop.client, || !is_listed(running, "Above"));
    let returned = dispatch_until(&mut desktop.client, || holds_pointer(&below));

    assert!(
        entered
            && lit.is_some_and(|(hover, total)| is_lit(hover, total))
            && left
            && closed
            && returned,
        "with the pointer resting at {pointer:?}, the window opening over it at {frame:?} must take it from the content below (entered {entered}, left {left}) and light its close button ({lit:?} as hover and total pixels), and closing it (closed {closed}) must return the pointer below (returned {returned}), all without pointer motion"
    );
}
