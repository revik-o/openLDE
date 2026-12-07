mod title_bar_actions_support;

use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

use title_bar_actions_support::{
    TYPED, TitleBarDesktop, button_event_count, close_button_bounds, close_button_centre,
    content_point, dispatch_until, drag_area_point, frame_of, point_beside, poll_until,
    start_desktop, titles_bottom_to_top,
};

const DRAG_RIGHT: i32 = 120;
const DRAG_DOWN: i32 = 80;
const SCHEMES: [ColourScheme; 2] = [ColourScheme::Light, ColourScheme::Dark];

fn is_listed(running: &RunningCompositor, title: &str) -> bool {
    titles_bottom_to_top(running)
        .iter()
        .any(|listed| listed == title)
}

fn covers(frame: Rectangle, (x, y): (i32, i32)) -> bool {
    (frame.x..frame.x + frame.width).contains(&x) && (frame.y..frame.y + frame.height).contains(&y)
}

fn bounded_pixels((left, top, width, height): (i32, i32, u32, u32)) -> Vec<(u32, u32)> {
    (0..height.cast_signed())
        .flat_map(|row| (0..width.cast_signed()).map(move |column| (left + column, top + row)))
        .filter_map(|(x, y)| u32::try_from(x).ok().zip(u32::try_from(y).ok()))
        .collect()
}

fn colours_at(running: &RunningCompositor, pixels: &[(u32, u32)]) -> Option<Vec<[u8; 4]>> {
    let frame = running.render_frame().ok()?;
    pixels.iter().map(|&(x, y)| frame.pixel_at(x, y)).collect()
}

fn close_hover_count(colours: &[[u8; 4]]) -> usize {
    let hover_colours = SCHEMES
        .into_iter()
        .map(|scheme| TitleBarTokens::for_scheme(scheme).close_hover_background())
        .map(|colour| [colour.red(), colour.green(), colour.blue(), colour.alpha()])
        .collect::<Vec<_>>();
    colours
        .iter()
        .filter(|colour| hover_colours.contains(colour))
        .count()
}

fn drag_from(desktop: &TitleBarDesktop, (x, y): (i32, i32)) -> Result<(), CompositorError> {
    desktop.press_at((x, y))?;
    desktop.move_pointer((x + DRAG_RIGHT / 2, y + DRAG_DOWN / 2))?;
    desktop.release_at((x + DRAG_RIGHT, y + DRAG_DOWN))
}

fn shifted(frame: Rectangle) -> Rectangle {
    Rectangle::builder()
        .x(frame.x + DRAG_RIGHT)
        .y(frame.y + DRAG_DOWN)
        .width(frame.width)
        .height(frame.height)
        .build()
}

fn lower_right_inside((left, top, width, height): (i32, i32, u32, u32)) -> (i32, i32) {
    (
        left + width.cast_signed() - 2,
        top + height.cast_signed() - 2,
    )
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
