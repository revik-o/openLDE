use openlde_compositor::CapturedFrame;
use openlde_end_to_end_testing::{
    DecorationPreference, Rectangle as GeometryRectangle, TestWindow,
};
use openlde_window_management::Rectangle;

mod background_support;
mod window_shadows_support;

use window_shadows_support::{
    HALF_TRANSPARENT_FILL, OPAQUE_FILL, SIDES, ShadowDesktop, Side, WINDOW_HEIGHT, WINDOW_WIDTH,
    all_background, darkness, focused_shadow, inside_bottom_corners, is_bare,
    is_shadow_over_background, is_shadowed, near_darkness, outermost_corners, outside, pixel,
    reach, start_desktop, unfocused_shadow, viewport_shadows,
};

const TITLE: &str = "Shadowed";
const OTHER_TITLE: &str = "Other";
const SHADOW_MARGIN: u32 = 20;
const AWAY: (i32, i32) = (500, 250);
const PARKED_POINTER: (i32, i32) = (5, 5);
const BLENDED_COLOUR: [u8; 4] = [126, 158, 190, 255];

type LowerDarkness = (i32, i32);

type SingleWindow = (ShadowDesktop, TestWindow, Rectangle);

fn single_window() -> Option<SingleWindow> {
    let mut desktop = start_desktop()?;
    let window = desktop.open_decorated(TITLE)?;
    let frame = desktop.frame(TITLE)?;
    Some((desktop, window, frame))
}

fn beyond_the_blur(area: Rectangle) -> [(i32, i32); 4] {
    let shadow = focused_shadow();
    let blur = shadow.blur_radius().cast_signed() + 2;
    SIDES.map(|side| match side {
        Side::Below => outside(area, side, blur + shadow.offset().1),
        _ => outside(area, side, blur),
    })
}

#[test]
fn decorated_window_casts_a_shadow_around_and_below_it() {
    let (desktop, _window, frame) = single_window().expect("open a server-side window");

    let capture = desktop.capture().expect("capture the window");
    let near = near_darkness(&capture, frame).expect("sample beside the window");
    let far = beyond_the_blur(frame).map(|point| darkness(&capture, point));
    let [above, below, left, right] = near;

    assert_eq!(
        (
            near.map(|value| value > 0),
            below > above && below > left && below > right,
            far
        ),
        ([true; 4], true, [Some(0); 4]),
        "(darker than the background just above, below, left and right; darkest below; darkness beyond the blur radius): near darkness was {near:?}"
    );
}

fn lower_darkness(capture: &CapturedFrame, area: Rectangle) -> Option<LowerDarkness> {
    let unfocused = unfocused_shadow();
    let past_unfocused = unfocused.blur_radius().cast_signed() + unfocused.offset().1 + 2;
    Some((
        darkness(capture, outside(area, Side::Below, 2))?,
        darkness(capture, outside(area, Side::Below, past_unfocused))?,
    ))
}

fn focused_then_unfocused() -> Option<(LowerDarkness, LowerDarkness)> {
    let (mut desktop, _window, frame) = single_window()?;
    let focused = lower_darkness(&desktop.capture()?, frame)?;
    let _other = desktop.open_decorated(OTHER_TITLE)?;
    desktop.drag_window(OTHER_TITLE, AWAY)?;
    desktop.move_pointer(PARKED_POINTER)?;
    let unfocused = lower_darkness(&desktop.capture()?, frame)?;
    Some((focused, unfocused))
}

#[test]
fn focused_window_shadow_is_larger() {
    let (focused, unfocused) =
        focused_then_unfocused().expect("capture one window focused and then unfocused");

    assert_eq!(
        (
            focused.0 > unfocused.0,
            unfocused.0 > 0,
            focused.1 > 0,
            unfocused.1
        ),
        (true, true, true, 0),
        "(darker when focused, still shadowed when unfocused, focused shadow reaches past the unfocused one, unfocused darkness out there): below the window (2 px, past the unfocused reach) focused {focused:?}, unfocused {unfocused:?}"
    );
}

type ShownWindow = (CapturedFrame, Rectangle);

fn shown_window(
    decoration: DecorationPreference,
    geometry: Option<GeometryRectangle>,
    fill: (u8, bool),
) -> Option<ShownWindow> {
    let mut desktop = start_desktop()?;
    let _window = desktop.open_window(TITLE, (decoration, geometry, fill))?;
    let frame = desktop.frame(TITLE)?;
    Some((desktop.capture()?, frame))
}

fn client_side_surface(margin: u32, fill: (u8, bool)) -> Option<ShownWindow> {
    let geometry = GeometryRectangle::builder()
        .x(margin)
        .y(margin)
        .width(WINDOW_WIDTH - 2 * margin)
        .height(WINDOW_HEIGHT - 2 * margin)
        .build();
    shown_window(DecorationPreference::ClientSide, Some(geometry), fill)
}

#[test]
fn client_side_window_with_shadow_margins_gets_no_second_shadow() {
    let (inset, inset_surface) =
        client_side_surface(SHADOW_MARGIN, OPAQUE_FILL).expect("open a window with shadow margins");
    let (filled, filled_surface) = client_side_surface(0, OPAQUE_FILL)
        .expect("open a window whose geometry fills its surface");

    let seen = (
        is_bare(&inset, inset_surface),
        is_shadowed(&filled, filled_surface),
    );

    assert_eq!(
        seen,
        (true, true),
        "(no shadow around the client-side window with margins, shadow around the one whose geometry fills its surface)"
    );
}

fn pixels_unlike(capture: &CapturedFrame, area: Rectangle, colour: [u8; 4]) -> Vec<(i32, i32)> {
    (area.y..area.y + area.height)
        .flat_map(|y| (area.x..area.x + area.width).map(move |x| (x, y)))
        .filter(|&point| pixel(capture, point) != Some(colour))
        .collect()
}

#[test]
fn translucent_window_interior_is_not_darkened_by_its_shadow() {
    let (capture, surface) = client_side_surface(0, HALF_TRANSPARENT_FILL)
        .expect("open a translucent window whose geometry fills its surface");

    let unlike = pixels_unlike(&capture, surface, BLENDED_COLOUR);
    let first = unlike.first().map(|&point| (point, pixel(&capture, point)));

    assert_eq!(
        ((surface.width, surface.height), unlike.len(), first),
        (
            (WINDOW_WIDTH.cast_signed(), WINDOW_HEIGHT.cast_signed()),
            0,
            None
        ),
        "(surface size, interior pixels that differ from the {BLENDED_COLOUR:?} blend of the 50 % buffer and the background, first of them with its colour)"
    );
}

#[test]
fn shadow_still_reaches_the_window_edge() {
    let (capture, surface) = client_side_surface(0, HALF_TRANSPARENT_FILL)
        .expect("open a translucent window whose geometry fills its surface");

    let adjacent = SIDES.map(|side| darkness(&capture, outside(surface, side, 0)));

    assert_eq!(
        adjacent.map(|value| value.is_some_and(|darker| darker > 0)),
        [true; 4],
        "(darker than the background on the pixel just outside the top, bottom, left and right edges): darkness was {adjacent:?}"
    );
}

#[test]
fn translucent_server_side_window_corner_is_not_darkened_by_its_shadow() {
    let (capture, frame) = shown_window(
        DecorationPreference::ServerSide,
        None,
        HALF_TRANSPARENT_FILL,
    )
    .expect("open a translucent server-side window");

    let inside = inside_bottom_corners(frame);
    let unlike: Vec<_> = inside
        .iter()
        .map(|&point| (point, pixel(&capture, point)))
        .filter(|&(_, colour)| colour != Some(BLENDED_COLOUR))
        .collect();

    assert_eq!(
        (
            frame.height > WINDOW_HEIGHT.cast_signed(),
            inside.is_empty(),
            unlike
        ),
        (true, false, Vec::new()),
        "(the window has a title bar, no pixel was sampled, pixels inside the rounded bottom corners that differ from the {BLENDED_COLOUR:?} blend of the 50 % buffer and the background)"
    );
}

#[test]
fn shadow_fills_the_outside_of_the_rounded_corner() {
    let (capture, frame) = shown_window(DecorationPreference::ServerSide, None, OPAQUE_FILL)
        .expect("open a server-side window");

    let colours = outermost_corners(frame).map(|point| pixel(&capture, point));

    assert_eq!(
        colours.map(|colour| colour.is_some_and(is_shadow_over_background)),
        [true; 4],
        "(shadow over the background, neither plain background nor window, on the outermost top left, top right, bottom left and bottom right pixels): colours were {colours:?}"
    );
}

#[derive(Clone, Copy)]
enum CoveringState {
    Maximized,
    Fullscreen,
}

fn shadow_before_and_after(state: CoveringState) -> Option<(bool, bool)> {
    let mut desktop = start_desktop()?;
    let window = desktop.open_decorated(TITLE)?;
    let floating = desktop.frame(TITLE)?;
    let before = is_shadowed(&desktop.capture()?, floating);
    match state {
        CoveringState::Maximized => desktop.client.request_maximize(&window),
        CoveringState::Fullscreen => desktop.client.request_fullscreen(&window),
    }
    .ok()?;
    desktop
        .client
        .commit_window_size(&window, (WINDOW_WIDTH, WINDOW_HEIGHT))
        .ok()?;
    let area = desktop.frame(TITLE)?;
    let capture = desktop.capture()?;
    let far_corner = (
        capture.width().cast_signed() - 1,
        capture.height().cast_signed() - 1,
    );
    let surroundings = pixel(&capture, far_corner);
    let uniform = [Side::Below, Side::Right]
        .into_iter()
        .all(|side| pixel(&capture, outside(area, side, 2)) == surroundings);
    Some((before, uniform))
}

#[test]
#[ignore = "T-1033: failing until implemented"]
fn fullscreen_and_maximized_windows_have_no_shadow() {
    let seen = [CoveringState::Maximized, CoveringState::Fullscreen].map(shadow_before_and_after);

    assert_eq!(
        seen,
        [Some((true, true)); 2],
        "(shadow while floating, no shadow once covering: the pixels beside a small buffer equal the far corner of the output) for a maximized and a fullscreen window"
    );
}

#[test]
fn viewport_destination_decides_whether_a_window_casts_a_shadow() {
    assert_eq!(
        viewport_shadows(),
        Ok([true; 4]),
        "(shadow with a filling geometry over a smaller and over a larger buffer; none with shadow margins all around and only right and below)"
    );
}

#[test]
fn moving_a_window_leaves_no_shadow_behind() {
    let (desktop, _window, old) = single_window().expect("open a server-side window");
    let before = desktop.capture().expect("capture before the move");

    desktop.drag_window(TITLE, AWAY).expect("drag the window");
    let new = desktop.frame(TITLE).expect("find the moved window");
    let after = desktop.capture().expect("capture after the move");

    assert_eq!(
        (
            is_shadowed(&before, old),
            new.x - old.x,
            is_shadowed(&after, new),
            all_background(&after, reach(focused_shadow(), old)),
        ),
        (true, AWAY.0, true, true),
        "(shadow before the move, distance moved to the right, shadow at the new place, only background where the window and its shadow were)"
    );
}
