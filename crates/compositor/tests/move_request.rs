#[expect(
    dead_code,
    unused_imports,
    reason = "this test binary uses only a part of the shared title bar helpers"
)]
mod title_bar_actions_support;

use openlde_end_to_end_testing::{DecorationPreference, PointerEvent, TestWindow};
use openlde_window_management::Rectangle;

use title_bar_actions_support::{
    DRAG_DOWN, DRAG_RIGHT, TitleBarDesktop, content_point, dispatch_until, frame_of, holds_pointer,
    moved_by, poll_until, shifted, start_desktop,
};

const TITLE: &str = "Dragged";
const STEPS: i32 = 4;
const AFTER_RELEASE_RIGHT: i32 = 30;
const AFTER_RELEASE_DOWN: i32 = 20;

fn enter_count(window: &TestWindow) -> usize {
    window
        .pointer_events()
        .iter()
        .filter(|event| matches!(event, PointerEvent::Enter { .. }))
        .count()
}

fn drag_steps() -> impl Iterator<Item = (i32, i32)> {
    (1..=STEPS).map(|step| (DRAG_RIGHT * step / STEPS, DRAG_DOWN * step / STEPS))
}

fn frame_after_step(
    desktop: &TitleBarDesktop,
    (left, top): (i32, i32),
    (before, travelled): (Rectangle, (i32, i32)),
) -> Option<Rectangle> {
    desktop
        .move_pointer((left + travelled.0, top + travelled.1))
        .ok()?;
    let expected = moved_by(before, travelled);
    poll_until(
        || frame_of(&desktop.running, TITLE),
        |frame| *frame == expected,
    )
}

#[test]
fn move_request_follows_pointer_until_release() {
    let mut desktop = start_desktop("move-request-drag").expect("start the compositor and connect");
    let window = desktop
        .open_decorated_window(TITLE, DecorationPreference::ClientSide)
        .expect("open a client-side decorated window");
    let before = frame_of(&desktop.running, TITLE).expect("read the window frame");
    let press = content_point(before);
    let serial = desktop
        .hold_at(&window, press)
        .expect("press and hold on the content");
    desktop
        .client
        .request_move(&window, serial)
        .expect("request a move with the press serial");
    let left = dispatch_until(&mut desktop.client, || !holds_pointer(&window));
    let followed: Vec<_> = drag_steps()
        .map(|travelled| frame_after_step(&desktop, press, (before, travelled)))
        .collect();
    let entered = enter_count(&window);
    let end = (press.0 + DRAG_RIGHT, press.1 + DRAG_DOWN);
    desktop.release_at(end).expect("release the button");
    desktop
        .move_pointer((end.0 + AFTER_RELEASE_RIGHT, end.1 + AFTER_RELEASE_DOWN))
        .expect("move the pointer after the release");
    let returned = dispatch_until(&mut desktop.client, || {
        enter_count(&window) > entered && holds_pointer(&window)
    });
    let expected: Vec<_> = drag_steps()
        .map(|travelled| Some(moved_by(before, travelled)))
        .collect();

    assert_eq!(
        (left, followed, returned, frame_of(&desktop.running, TITLE)),
        (true, expected, true, Some(shifted(before))),
        "after xdg_toplevel.move with the press serial {serial} held at {press:?} on the client-side decorated window framed at {before:?}, the window must lose pointer focus, its frame must follow each pointer step up to ({DRAG_RIGHT}, {DRAG_DOWN}), the release must give it wl_pointer.enter again, and the frame must stay when the pointer moves afterwards"
    );
}
