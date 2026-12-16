mod background_support;
mod buffer_support;
mod fullscreen_support;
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
    reason = "this test binary uses only a part of the shared shell event helpers"
)]
mod shell_events_support;
mod temporary_compositor;
mod temporary_compositor_stop;
mod toplevel_support;

use fullscreen_support::early::started_fullscreen;
use fullscreen_support::fill::centred_on_black;
use fullscreen_support::fill_click::click_on_the_fill;
use fullscreen_support::held_press::{DragRequest, held_press};
use fullscreen_support::moved::moved_to_the_other_output;
use fullscreen_support::oversized::{
    click_beside_an_oversized_fullscreen_window, surface_reaching_across_the_left_boundary,
};
use fullscreen_support::repeated::repeated_request;
use fullscreen_support::returning::{
    floating_left_after_the_output_returned, maximized_left_after_the_earlier_output_returned,
    maximized_left_after_the_output_returned,
};
use fullscreen_support::two_outputs::{open_two_outputs, output_area};
use fullscreen_support::{await_seen, covering_of, covers, left_fullscreen, observe};
use maximize_support::{bar_height, open_maximize_desktop};

const CONTENT_COLOUR: [u8; 4] = [32, 96, 160, 255];

#[test]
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
fn fullscreen_window_ignores_move_and_resize_requests() {
    let first = output_area(0).expect("describe the first output");
    let requests = [DragRequest::Move, DragRequest::Resize];

    let floating = requests.map(|request| held_press(request, false));
    let fullscreen = requests.map(|request| held_press(request, true));

    let accepted = floating.map(|held| held.map(|(fresh, before, after)| (fresh, before != after)));
    let ignored = fullscreen.map(|held| {
        held.map(|(fresh, before, after)| (fresh, before == covering_of(first), after == before))
    });
    assert_eq!(
        (accepted, ignored),
        ([Some((true, true)); 2], [Some((true, true, true)); 2]),
        "([(serial is from the current press, window changed)] for a floating window as control, [(serial is from the current press, covers the first output before, unchanged after)] for a fullscreen one) for a move and a resize request followed by pointer motion into the second output while the press is held: a fullscreen window must not move or resize, where a floating one does"
    );
}

#[test]
fn a_smaller_fullscreen_buffer_is_centred_on_black() {
    let (centred, over_beneath, not_black) =
        centred_on_black().expect("fullscreen a window that commits a smaller buffer");

    assert_eq!(
        (centred, over_beneath, not_black),
        (true, true, Vec::new()),
        "(the 200x120 buffer is shown at the centre of the output, at least two sample points lie over the window beneath, samples that are not opaque black: ((x, y), colour)) around the buffer, at the output corners and over the window beneath it"
    );
}

#[test]
fn a_repeated_fullscreen_request_is_answered() {
    let (configures, covering) =
        repeated_request().expect("ask a fullscreen window to be fullscreen again");

    assert_eq!(
        (configures.1 > configures.0, covering.0),
        (true, covering.1),
        "(a configure arrived after the repeated set_fullscreen, the window still covers the output): configures before and after were {configures:?}"
    );
}

#[test]
fn leaving_fullscreen_after_its_output_returns_restores_the_maximized_place() {
    let (returned, expected) = maximized_left_after_the_output_returned()
        .expect("remove and return the fullscreen output of a maximized window");

    assert_eq!(
        returned, expected,
        "([covering on the second output before it is removed, covering on the first after the removal], ((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen) for a window that was maximized on the first output: it must cover the second, then the first, and be maximized on the first output again"
    );
}

#[test]
fn fullscreen_moved_to_another_output_is_configured() {
    let (configured, covering) =
        moved_to_the_other_output().expect("move a fullscreen window to an equal output");

    assert_eq!(
        (configured, covering.0),
        (true, covering.1),
        "(a configure arrived after set_fullscreen for the other output of the same size, the (configured fullscreen, frame, configured size) the window reached): the request must be answered with a configure and the window must cover the second output"
    );
}

#[test]
fn leaving_fullscreen_after_its_output_returns_restores_the_floating_frame() {
    let (started_on_first, returned, expected) = floating_left_after_the_output_returned()
        .expect("remove and return the fullscreen output of a floating window");

    assert_eq!(
        (started_on_first, returned),
        (true, expected),
        "(the floating window started on the first output, ([covering on the second output before it is removed, covering on the first after the removal], ((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen)): the floating frame on the first output must be restored"
    );
}

#[test]
fn a_click_on_the_fullscreen_fill_reaches_no_window_beneath() {
    let (checks, reached_beneath) =
        click_on_the_fill().expect("click the black fill over a hidden window");

    assert_eq!(
        (checks, reached_beneath),
        ([true; 3], Vec::new()),
        "([the clicked point is black before the click, still black after it, a control click on the buffer reaches the fullscreen window], pointer events the hidden window beneath received): a click on the black fill must reach no other window nor raise it"
    );
}

#[test]
fn a_fullscreen_buffer_larger_than_its_output_stays_on_it() {
    let (checks, reached_from_neighbour) = click_beside_an_oversized_fullscreen_window()
        .expect("move a fullscreen window to a smaller output before it commits a new size");

    let (spill_checks, spilled, reached_beside) = surface_reaching_across_the_left_boundary()
        .expect("move a fullscreen window with a surface reaching into the left neighbour");

    assert_eq!(
        (checks, reached_from_neighbour),
        ([true; 4], Vec::new()),
        "([the window covered the larger output, its frame is then the smaller output, the old buffer is drawn there, a control click there reaches it], pointer events it received from clicks on the neighbouring output, at 125% to the right): the buffer of the old size must not take input outside the window's output"
    );
    assert_eq!(
        (spill_checks, spilled, reached_beside),
        ([true; 4], Vec::new(), Vec::new()),
        "([the window covered the 125% neighbour, its subsurface is drawn there, its frame is then the output to the right, a control click there reaches it], captured neighbour pixels showing the subsurface left of the boundary, pointer events from a click there): nothing of the window may cross into the neighbouring output"
    );
}

#[test]
fn leaving_fullscreen_after_the_earlier_output_returns_restores_it() {
    let (returned, expected) = maximized_left_after_the_earlier_output_returned()
        .expect("remove and return the output a fullscreen window was maximized on");

    assert_eq!(
        returned, expected,
        "([covering on the second output before the first is removed, covering on it after the removal], ((configured fullscreen, maximized), (fullscreen, frame, configured size)) after unset_fullscreen) for a window that was maximized on the first output: it must be maximized on the returned first output again"
    );
}

#[test]
fn fullscreen_asked_before_the_first_commit_is_answered_in_the_initial_configure() {
    let started = started_fullscreen()
        .expect("map a window that asks for fullscreen before its first commit");
    let output = started.output;
    let other_colours: Vec<_> = started
        .samples
        .into_iter()
        .filter(|&(_, colour)| colour != Some(CONTENT_COLOUR))
        .collect();

    assert_eq!(
        (started.initial_size, started.frame, other_colours),
        (
            Some((output.width, output.height)),
            Some(output),
            Vec::new()
        ),
        "(size of the initial configure if it had the fullscreen state, frame of the first mapped window, samples that are not the window colour {CONTENT_COLOUR:?}: ((x, y), colour)) for set_fullscreen before the first commit: the initial configure must already ask for the whole output {output:?} and the window must cover it from the start"
    );
}
