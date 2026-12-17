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
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared maximize helpers"
)]
mod maximize_support;
#[path = "fullscreen_support/native_pixels.rs"]
mod native_pixels;
#[expect(
    dead_code,
    reason = "this test binary uses only the output records of the hotplug helpers"
)]
mod output_hotplug_support;
#[path = "fullscreen_support/popup_clip.rs"]
mod popup_clip;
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

use native_pixels::{drawn_on_the_neighbour_boundary, uncovered_at_fractional_scales};
use popup_clip::popup_left_across_the_boundary;

#[test]
fn a_fullscreen_window_at_fractional_scale_covers_every_physical_column() {
    let uncovered = uncovered_at_fractional_scales()
        .expect("fullscreen a window on a 1920x1080 output at two fractional scales");

    assert_eq!(
        uncovered,
        Vec::new(),
        "((scale, (last column and last row samples showing the black backdrop or the background colour)) captured at the output's native 1920x1080 size): a fullscreen window must cover every physical pixel of its output"
    );
}

#[test]
fn an_old_buffer_never_draws_on_a_fractionally_scaled_neighbour() {
    let (moved, spilled) = drawn_on_the_neighbour_boundary()
        .expect("move a fullscreen window to the smaller right output with its old buffer held");

    assert_eq!(
        (moved, spilled),
        (true, Vec::new()),
        "(window moved to the right output, last-column samples of the left 1920x1080 output at scale 2.25 that are not the black background, captured at its native size): the old buffer must not draw on the neighbour"
    );
}

#[test]
fn a_fullscreen_windows_popup_stays_on_its_output_while_moving() {
    let (checks, drawn_across, reached) = popup_left_across_the_boundary()
        .expect("move a fullscreen window with an open popup to the smaller output");

    assert_eq!(
        (checks, drawn_across, reached),
        ([true; 3], Vec::new(), Vec::new()),
        "([popup drawn before the move, window moved, control click reached the window], popup pixels on the neighbour past the selected output's edge, pointer events the popup received from a click there): the popup must be clipped to the selected output and the click must reach the neighbour"
    );
}
