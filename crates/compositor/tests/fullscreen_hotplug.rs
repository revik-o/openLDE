#[expect(
    dead_code,
    reason = "this test binary does not start on the background"
)]
mod background_support;
#[expect(dead_code, reason = "this test binary attaches no buffers of its own")]
mod buffer_support;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared fullscreen helpers"
)]
mod fullscreen_support;
#[path = "fullscreen_support/hotplug.rs"]
mod hotplug;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared maximize helpers"
)]
mod maximize_support;
#[expect(
    dead_code,
    reason = "this test binary uses only the output records of the hotplug helpers"
)]
mod output_hotplug_support;
mod registry_support;
mod screens_support;
#[expect(
    dead_code,
    reason = "this test binary does not use the shared shell events"
)]
mod shell_events_support;
mod temporary_compositor;
#[expect(dead_code, reason = "this test binary stops no compositor itself")]
mod temporary_compositor_stop;
#[expect(
    dead_code,
    reason = "this test binary creates no toplevel through the shared helpers"
)]
mod toplevel_support;
#[path = "fullscreen_support/unplugged_request.rs"]
mod unplugged_request;

use hotplug::{
    covering_after_a_neighbour_grew, covering_after_its_own_output_shrank,
    floating_again_when_the_output_returns_after_leaving,
    maximized_again_when_the_only_output_returns_after_leaving,
    maximized_again_when_the_output_returns_after_leaving, maximized_left_after_a_later_request,
    maximized_left_after_a_neighbour_shift, maximized_left_after_both_outputs_returned,
};
use unplugged_request::initial_configure_after_unplugging;

#[test]
fn leaving_fullscreen_after_two_outputs_return_restores_the_maximized_place() {
    let (actual, expected) = maximized_left_after_both_outputs_returned()
        .expect("unplug and reconnect the maximized and the fullscreen output");

    assert_eq!(
        actual, expected,
        "[unplugging the second then the first output, the first then the second]: (covering on the third output while both are away, covering on the second output once both are back, ((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen) for a window maximized on the first output and fullscreen on the second: it must cover the third, then the second again, and be maximized on the first output again"
    );
}

#[test]
fn a_fullscreen_request_for_an_unplugged_output_is_answered_on_a_remaining_one() {
    let configured = initial_configure_after_unplugging([(1280, 800), (1024, 768)])
        .expect("unplug the requested output before the first commit");

    assert_eq!(
        configured,
        ((1280, 800), true),
        "(size, fullscreen state) of the initial configure after set_fullscreen(second output) and unplugging that output before the first commit: it must carry the size of the remaining 1280x800 output, not of the unplugged 1024x768 one"
    );
}

#[test]
fn a_fullscreen_window_stays_on_its_output_when_a_neighbour_changes_mode() {
    let (actual, expected) =
        covering_after_a_neighbour_grew().expect("grow the output left of a fullscreen window");

    assert_eq!(
        actual, expected,
        "((configured fullscreen, frame, configured size) on the right output, after the left output grew from 1280x800 to 1920x1080): the window must cover the right output at its new position"
    );
}

#[test]
fn a_fullscreen_window_follows_its_own_output_when_it_shrinks() {
    let (actual, expected) = covering_after_its_own_output_shrank()
        .expect("shrink the output of a fullscreen window to under half its width");

    assert_eq!(
        actual, expected,
        "((configured fullscreen, frame, configured size) on the left output, after it shrank from 1280x800 to 600x500): the window must cover the shrunk left output, not its neighbour"
    );
}

#[test]
fn a_later_fullscreen_request_keeps_the_earlier_return_place() {
    let (actual, expected) = maximized_left_after_a_later_request()
        .expect("ask for a third output while the maximized output is unplugged");

    assert_eq!(
        actual, expected,
        "(covering after asking for the third output while the first is unplugged, covering once the first is back, ((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen) for a window maximized on the first output: it must stay on the third output and then be maximized on the returned first output"
    );
}

#[test]
fn a_neighbour_shift_leaves_the_return_place_on_its_own_output() {
    let (actual, expected) = maximized_left_after_a_neighbour_shift()
        .expect("grow the output a fullscreen window was maximized on");

    assert_eq!(
        actual, expected,
        "(covering on the second output, covering on it after the first grew from 1280x800 to 1920x1080, ((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen) for a window maximized on the first output: it must be maximized to the first output's new usable area"
    );
}

#[test]
fn leaving_fullscreen_while_the_return_output_is_unplugged_returns_there_when_it_comes_back() {
    let (actual, expected) = maximized_again_when_the_output_returns_after_leaving()
        .expect("unplug the maximized output of a fullscreen window, leave, reconnect it");

    assert_eq!(
        actual, expected,
        "(((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen while the first output is unplugged, the same once the first output is back) for a window maximized on the first output and fullscreen on the second: it must be maximized on the second output, then maximized on the returned first output"
    );
}

#[test]
fn a_floating_window_leaving_fullscreen_while_its_output_is_unplugged_returns_there() {
    let (actual, expected) = floating_again_when_the_output_returns_after_leaving()
        .expect("unplug the first output of a floating window made fullscreen on the second, leave, reconnect it");

    assert_eq!(
        actual, expected,
        "((configured fullscreen, maximized), (fullscreen, frame, configured size)) once the first output is back after unset_fullscreen while it was unplugged, for a window floating on the first output and fullscreen on the second: it must be floating on the returned first output at the same offset from its origin and with the same size"
    );
}

#[test]
fn leaving_fullscreen_with_no_output_connected_returns_when_the_output_comes_back() {
    let (actual, expected) = maximized_again_when_the_only_output_returns_after_leaving()
        .expect("unplug the only output of a fullscreen window, leave, reconnect it");

    assert_eq!(
        actual, expected,
        "((configured fullscreen, maximized), (fullscreen, frame, configured size)) once the only output is back as a 1024x768 output after unset_fullscreen while no output was connected, for a window maximized on the 1280x800 output and fullscreen on it: it must be maximized on the returned output with its new usable area, not fullscreen and not at the old size"
    );
}
