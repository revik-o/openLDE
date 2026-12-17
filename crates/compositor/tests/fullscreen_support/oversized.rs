use openlde_end_to_end_testing::{
    Colour, PointerEvent, SharedMemoryBuffer, SurfaceSession, TestSubsurface,
};

use super::clicks::{LEFT_BUTTON, RIGHT_BUTTON, await_control_press, click_at, events_since};
use super::fill::shown;
use super::two_outputs::{SCALED_SCREEN, TwoOutputs, UNSCALED_SCREEN, area_in, open_screens};
use super::{await_seen, covering_of};

const SMALLER_LEFT_NAME: &str = "TEST-1";
const SMALLER_RIGHT_NAME: &str = "TEST-2";
const WINDOW_COLOUR: [u8; 4] = [90, 60, 30, 255];
const CHILD_COLOUR: [u8; 4] = [200, 40, 40, 255];
const ROW: i32 = 400;
const REST: (i32, i32) = (200, 200);
const INSIDE: (i32, i32) = (600, ROW);
const NEIGHBOUR_DEPTH: i32 = 26;
const CHILD_ON_NEIGHBOUR: (i32, i32) = (100, 300);
const CHILD_ACROSS: (i32, i32) = (-40, 300);
const CAPTURED_ON_NEIGHBOUR: (i32, i32) = (110, 310);
const CAPTURED_ACROSS: [(i32, i32); 3] = [(2012, 310), (2040, 310), (2047, 310)];
const BESIDE_ON_THE_LEFT: (i32, i32) = (2040, 310);
const INSIDE_ON_THE_RIGHT: (i32, i32) = (2648, ROW);

type Oversized = ([bool; 4], Vec<PointerEvent>);
type Spill = ([bool; 4], Vec<(i32, i32)>, Vec<PointerEvent>);

pub fn move_to_the_smaller_output(
    desktop: &mut TwoOutputs,
    (index, name): (usize, &str),
) -> Option<bool> {
    let smaller = area_in(desktop.sizes, index)?;
    desktop.window.hold_configures();
    desktop
        .client
        .request_fullscreen_on(&desktop.window, name)
        .ok()?;
    let moved = await_seen(|| desktop.observe(), |seen| seen.1.1 == Some(smaller));
    Some(moved.1.1 == covering_of(smaller).1)
}

pub fn colours_at(desktop: &TwoOutputs, points: &[(i32, i32)]) -> Option<Vec<Option<[u8; 4]>>> {
    desktop
        .running
        .move_pointer_to(f64::from(REST.0), f64::from(REST.1))
        .ok()?;
    let capture = desktop.running.render_frame().ok()?;
    Some(
        points
            .iter()
            .map(|&point| shown(&capture, point).1)
            .collect(),
    )
}

fn click_outside_then_inside(
    desktop: &mut TwoOutputs,
    outside: &[(i32, i32)],
    inside: (i32, i32),
) -> Option<(Vec<PointerEvent>, bool)> {
    desktop.observe();
    let earlier = desktop.window.pointer_events().len();
    outside
        .iter()
        .try_for_each(|&point| click_at(&desktop.running, point, LEFT_BUTTON))?;
    desktop.observe();
    let reached = events_since(&desktop.window, earlier);
    click_at(&desktop.running, inside, RIGHT_BUTTON)?;
    let control = await_control_press(&mut desktop.client, &[&desktop.window])?;
    Some((reached, control))
}

pub fn click_beside_an_oversized_fullscreen_window() -> Option<Oversized> {
    let mut desktop = open_screens([UNSCALED_SCREEN, SCALED_SCREEN])?;
    let (on_larger, wanted) = desktop.covering_after_asking_for(1)?;
    let moved = move_to_the_smaller_output(&mut desktop, (0, SMALLER_LEFT_NAME))?;
    let edge = area_in(desktop.sizes, 0)?.width;
    let drawn = colours_at(&desktop, &[INSIDE, (edge - 1, ROW)])? == [Some(WINDOW_COLOUR); 2];
    let outside = [(edge, ROW), (edge + NEIGHBOUR_DEPTH, ROW)];
    let (reached, control) = click_outside_then_inside(&mut desktop, &outside, INSIDE)?;
    Some(([on_larger == wanted, moved, drawn, control], reached))
}

fn add_child(desktop: &TwoOutputs) -> Option<(SurfaceSession, TestSubsurface)> {
    let mut session = desktop.client.surface_session().ok()?;
    let parent = desktop.window.surface();
    let child = session.create_subsurface(&parent);
    let buffer = SharedMemoryBuffer::builder()
        .width(80)
        .height(60)
        .colour(Colour::opaque(200, 40, 40))
        .build()
        .ok()?;
    child.set_position(CHILD_ON_NEIGHBOUR);
    session.commit_buffer(child.surface(), &buffer).ok()?;
    parent.commit();
    session.roundtrip().ok()?;
    Some((session, child))
}

fn reach_across(
    desktop: &TwoOutputs,
    (session, child): &mut (SurfaceSession, TestSubsurface),
) -> Option<()> {
    child.set_position(CHILD_ACROSS);
    desktop.window.surface().commit();
    session.roundtrip().ok()
}

fn spilled_points(desktop: &TwoOutputs) -> Option<Vec<(i32, i32)>> {
    let colours = colours_at(desktop, &CAPTURED_ACROSS)?;
    let spilled = CAPTURED_ACROSS
        .into_iter()
        .zip(colours)
        .filter(|&(_, colour)| colour.is_none_or(|colour| colour == CHILD_COLOUR))
        .map(|(point, _)| point)
        .collect();
    Some(spilled)
}

pub fn surface_reaching_across_the_left_boundary() -> Option<Spill> {
    let mut desktop = open_screens([SCALED_SCREEN, UNSCALED_SCREEN])?;
    let (on_neighbour, wanted) = desktop.covering_after_asking_for(0)?;
    let mut child = add_child(&desktop)?;
    let child_drawn = colours_at(&desktop, &[CAPTURED_ON_NEIGHBOUR])? == [Some(CHILD_COLOUR)];
    reach_across(&desktop, &mut child)?;
    let moved = move_to_the_smaller_output(&mut desktop, (1, SMALLER_RIGHT_NAME))?;
    let spilled = spilled_points(&desktop)?;
    let outside = [BESIDE_ON_THE_LEFT];
    let (reached, control) =
        click_outside_then_inside(&mut desktop, &outside, INSIDE_ON_THE_RIGHT)?;
    let checks = [on_neighbour == wanted, child_drawn, moved, control];
    Some((checks, spilled, reached))
}
