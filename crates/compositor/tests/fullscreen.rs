mod background_support;
mod fullscreen_support;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared maximize helpers"
)]
mod maximize_support;
mod screens_support;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared shell event helpers"
)]
mod shell_events_support;
mod temporary_compositor;

use fullscreen_support::held_press::fullscreen_after_requests;
use fullscreen_support::two_outputs::open_two_outputs;
use fullscreen_support::{await_seen, covering_of, covers, left_fullscreen, observe};
use maximize_support::{bar_height, open_maximize_desktop};

const CONTENT_COLOUR: [u8; 4] = [32, 96, 160, 255];

#[test]
#[ignore = "T-1033: failing until implemented"]
fn fullscreen_window_covers_output_without_title_bar() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let output = desktop.usable_area().expect("read the output size");
    desktop
        .client
        .request_fullscreen(&desktop.window)
        .expect("ask to be fullscreen");

    let seen = await_seen(|| observe(&mut desktop), |seen| covers(seen, output));
    let capture = desktop.running.render_frame().expect("capture the output");
    let bar = bar_height();
    let top_rows = [0, 1, bar / 2, bar - 1];
    let columns = [0, output.width / 2, output.width - 1];
    let other_colours: Vec<_> = top_rows
        .into_iter()
        .flat_map(|row| columns.map(|column| (column, row)))
        .filter_map(|(column, row)| {
            let colour = capture.pixel_at(column.cast_unsigned(), row.cast_unsigned());
            (colour != Some(CONTENT_COLOUR)).then_some(((column, row), colour))
        })
        .collect();

    assert_eq!(
        (seen.1, other_colours),
        (covering_of(output), Vec::new()),
        "((configured fullscreen, frame, configured size), top row pixels that are not the window colour {CONTENT_COLOUR:?}) after set_fullscreen on a server-decorated floating window: the window must be configured with the whole output {output:?} and its content, not a title bar, must fill the top rows, also at both corners"
    );
}

#[test]
#[ignore = "T-1033: failing until implemented"]
fn leaving_fullscreen_restores_geometry() {
    let floating = left_fullscreen(false).expect("fullscreen a floating window and leave");
    let maximized = left_fullscreen(true).expect("fullscreen a maximized window and leave");

    assert_eq!(
        (floating.0, maximized.0),
        (floating.1, maximized.1),
        "([(configured fullscreen, maximized), (fullscreen, frame, configured size)] while fullscreen and after unset_fullscreen) for a window that was floating and for one that was maximized: the state must drop, the floating window must get its earlier frame and the maximized one the usable area with the maximized state again"
    );
}

#[test]
#[ignore = "T-1033: failing until implemented"]
fn fullscreen_on_a_named_output_covers_that_output() {
    let mut desktop = open_two_outputs().expect("open a window on two outputs");

    let seen: Vec<_> = [1, 0]
        .into_iter()
        .map(|index| desktop.covering_after_asking_for(index))
        .collect();

    assert!(
        seen.iter()
            .all(|answer| answer.as_ref().is_some_and(|(seen, wanted)| seen == wanted)),
        "(the (configured fullscreen, frame, configured size) the window reached, the one set_fullscreen asked for) after asking for the second and then for the first output: {seen:?}"
    );
}

#[test]
#[ignore = "T-1033: failing until implemented"]
fn fullscreen_window_ignores_move_and_resize_requests() {
    let (output, seen) =
        fullscreen_after_requests().expect("fullscreen a window and send requests with a press");

    assert_eq!(
        seen,
        [covering_of(output); 3],
        "((configured fullscreen, frame, configured size) once fullscreen, while a move and while a resize request with a valid held press serial is followed by pointer motion): a fullscreen window must not move or resize"
    );
}
