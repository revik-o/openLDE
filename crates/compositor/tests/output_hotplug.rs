mod buffer_support;
mod output_hotplug_support;
mod registry_support;
mod screens_support;
mod temporary_compositor;
mod temporary_compositor_stop;
mod toplevel_support;

use std::collections::BTreeMap;
use std::thread::sleep;
use std::time::Duration;

use openlde_end_to_end_testing::TestClient;
use openlde_window_management::{OutputIdentifier, Rectangle};
use output_hotplug_support::OutputWatcher;
use output_hotplug_support::frames::{
    capture_with_pointer_at, differing_pixels, first_foreground_pixel,
};
use output_hotplug_support::records::{filling, output, single_screen};
use output_hotplug_support::returning::stranded_window_replugged;
use output_hotplug_support::returning::{maximized_window_replugged, moved_window_replugged};
use output_hotplug_support::window_driver::{
    LEFT_BUTTON, STRANDED, WIDE_SIZE, WINDOW, WINDOW_TITLE, drag_right, drag_to, lies_inside,
    maximize_on_second_output, open_window, placement, settle, start_drag, strand_windows,
};
use screens_support::{start_screens, start_with_outputs};

const RETIREMENT_WAIT: Duration = Duration::from_secs(12);

#[test]
fn removing_headless_output_reconfigures_clients() {
    let outputs = vec![output(1, (1280, 800)), output(2, (1024, 768))];
    let running = start_with_outputs("hotplug-remove", outputs).expect("start compositor");
    let mut watcher = OutputWatcher::connect(running.socket_path()).expect("watch outputs");
    let (mut client, window) =
        maximize_on_second_output(&running).expect("put a window on the second output");
    assert_eq!(
        placement(&running, &window),
        filling(1280, (1024, 768)),
        "the window must be maximized on the second output before it is removed"
    );

    running
        .disconnect_output(OutputIdentifier::new(2))
        .expect("disconnect the second output");
    watcher.synchronize().expect("read removed globals");
    settle(&mut client).expect("receive the new configure");

    assert_eq!(
        watcher.removed(),
        vec!["TEST-2".to_owned()],
        "the second wl_output global must be removed"
    );
    assert_eq!(
        placement(&running, &window),
        filling(0, (1280, 800)),
        "the window must be configured with and listed at the first output's usable area"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn an_output_connected_later_is_announced_to_bound_clients() {
    let running =
        start_with_outputs("hotplug-add", vec![output(1, (1280, 800))]).expect("start compositor");
    let mut watcher = OutputWatcher::connect(running.socket_path()).expect("watch outputs");

    running
        .connect_output(output(2, (1024, 768)))
        .expect("connect the second output");
    watcher.synchronize().expect("read new globals");

    assert_eq!(
        watcher.announced(),
        BTreeMap::from([
            ("TEST-1".to_owned(), (1280, 800)),
            ("TEST-2".to_owned(), (1024, 768)),
        ]),
        "a bound client must see the new output global with its mode"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn the_pointer_leaves_a_removed_output() {
    let outputs = vec![output(1, (800, 600)), output(2, (800, 600))];
    let running = start_with_outputs("hotplug-pointer", outputs).expect("start compositor");
    let shown = capture_with_pointer_at(&running, 400.0).expect("capture with the pointer");
    let parked = capture_with_pointer_at(&running, 1200.0).expect("capture without the pointer");
    assert!(
        differing_pixels(&shown, &parked) > 0,
        "the first output's frame must show whether the pointer is on it"
    );

    running
        .disconnect_output(OutputIdentifier::new(2))
        .expect("disconnect the second output");
    let after = running.render_frame().expect("capture after removal");

    assert!(
        differing_pixels(&after, &parked) > 0,
        "the pointer must be drawn inside the first output after the second is removed"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn a_client_may_ask_for_the_xdg_output_of_a_removed_output() {
    let outputs = vec![output(1, (1280, 800)), output(2, (1024, 768))];
    let running = start_with_outputs("hotplug-retired", outputs).expect("start compositor");
    let mut watcher = OutputWatcher::connect(running.socket_path()).expect("watch outputs");
    running
        .disconnect_output(OutputIdentifier::new(2))
        .expect("disconnect the second output");
    watcher.synchronize().expect("read removed globals");
    sleep(RETIREMENT_WAIT);

    let asked = watcher
        .ask_for_removed_logical_outputs()
        .map_err(|error| error.to_string());

    assert_eq!(
        (asked, running.render_frame().is_ok()),
        (Ok(1), true),
        "a request for a removed output must leave the client connected and the compositor running"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn a_window_dragged_on_a_removed_output_keeps_its_offset() {
    let outputs = vec![output(1, (1280, 800)), output(2, (1280, 800))];
    let running = start_with_outputs("hotplug-drag", outputs).expect("start compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let window = open_window(&mut client, WINDOW).expect("open a window");
    drag_right(&running, (&mut client, &window), (WINDOW_TITLE, 1280))
        .expect("drag onto the second output");
    let before = running
        .window_frame(WINDOW_TITLE)
        .expect("read the frame")
        .expect("find the window");
    assert!(
        before.x >= 1280,
        "the window must start on the second output"
    );
    start_drag(&running, (&mut client, &window), WINDOW_TITLE).expect("start a second drag");

    running
        .disconnect_output(OutputIdentifier::new(2))
        .expect("disconnect the second output");
    let removed = running.window_frame(WINDOW_TITLE).expect("read the frame");
    running
        .move_pointer_to(200.0, 200.0)
        .expect("move the pointer");
    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the button");
    let released = running.window_frame(WINDOW_TITLE).expect("read the frame");

    let expected = Some(Rectangle {
        x: before.x - 1280,
        ..before
    });
    assert_eq!(
        (removed, released),
        (expected, expected),
        "the drag must end at removal and the window must keep its offset"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn an_output_connected_after_the_last_was_removed_is_announced() {
    let running =
        start_screens("hotplug-replace", (None, Some(single_screen()))).expect("start compositor");
    let mut watcher = OutputWatcher::connect(running.socket_path()).expect("watch outputs");
    running
        .disconnect_output(OutputIdentifier::new(0))
        .expect("disconnect the only output");

    let connected = running
        .connect_output(output(2, (1024, 768)))
        .map_err(|error| format!("{error:?}"));
    watcher.synchronize().expect("read new globals");

    assert_eq!(
        (connected, watcher.announced().get("TEST-2").copied()),
        (Ok(()), Some((1024, 768))),
        "a replacement output of another mode must be announced to bound clients"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn a_window_below_a_shorter_remaining_output_is_brought_back() {
    let outputs = vec![output(1, (1280, 720)), output(2, (1280, 1080))];
    let running = start_with_outputs("hotplug-shorter", outputs).expect("start compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let window = open_window(&mut client, (WINDOW_TITLE, WIDE_SIZE)).expect("open a window");
    let target = (WINDOW_TITLE, (1000, 800));
    let dragged = drag_to(&running, (&mut client, &window), target).expect("drag the window");
    assert_eq!(
        (dragged.x, dragged.y),
        (1000, 800),
        "the window must start where only the right output shows it"
    );

    running
        .disconnect_output(OutputIdentifier::new(2))
        .expect("disconnect the right output");
    let frame = running
        .window_frame(WINDOW_TITLE)
        .expect("read the frame")
        .expect("find the window");

    assert!(
        lies_inside(frame, (1280, 720)),
        "the window must lie inside the remaining output, not at {frame:?}"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn windows_left_outside_come_back_when_a_smaller_output_connects() {
    let running = start_with_outputs("hotplug-smaller", vec![output(1, (1280, 800))])
        .expect("start compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let _windows = strand_windows(&running, &mut client).expect("drag the windows apart");
    running
        .disconnect_output(OutputIdentifier::new(1))
        .expect("disconnect the only output");

    running
        .connect_output(output(2, (640, 480)))
        .expect("connect a smaller output");
    let outside: Vec<_> = STRANDED
        .into_iter()
        .map(|(title, _)| (title, running.window_frame(title).ok().flatten()))
        .filter(|(_, frame)| !frame.is_some_and(|frame| lies_inside(frame, (640, 480))))
        .collect();

    assert_eq!(
        outside,
        Vec::new(),
        "every window must lie inside the replacement output"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn removing_the_last_output_leaves_only_the_background_in_captures() {
    let running =
        start_screens("hotplug-blank", (None, Some(single_screen()))).expect("start compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let _window = open_window(&mut client, WINDOW).expect("open a window");
    let mapped = running
        .window_frame(WINDOW_TITLE)
        .expect("read the frame")
        .expect("find the window");
    let shown = running.render_frame().expect("capture the window");
    assert!(
        first_foreground_pixel(&shown).is_some(),
        "the capture must show the window before the output is removed"
    );

    running
        .disconnect_output(OutputIdentifier::new(0))
        .expect("disconnect the only output");
    let blank = running.render_frame().expect("capture without outputs");
    let kept = running.window_frame(WINDOW_TITLE).expect("read the frame");

    assert_eq!(
        (first_foreground_pixel(&blank), kept),
        (None, Some(mapped)),
        "without outputs the capture must show only the background and the window must keep its frame"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn a_returning_output_gets_its_maximized_window_back() {
    let (seen, expected) = maximized_window_replugged().expect("replug the second output");
    assert_eq!(seen, expected, "the window must come back maximized");
}

#[test]
fn a_window_moved_after_the_removal_stays() {
    let (seen, expected) = moved_window_replugged().expect("replug the second output");
    assert_eq!(seen, expected, "only the window left alone must return");
}

#[test]
fn a_window_centred_outside_every_output_returns_to_its_old_place() {
    let (seen, expected) = stranded_window_replugged().expect("replug the second output");
    assert_eq!(
        seen, expected,
        "the window must return to its place on the second output"
    );
}
