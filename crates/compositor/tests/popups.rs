mod popup_support;

use std::time::Duration;

use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Anchor, ConstraintAdjustment, Gravity, PointerEvent, PopupRequest, TestClient, TestPopup,
    TestWindow,
};
use openlde_window_management::Rectangle as OutputRectangle;

use popup_support::{
    LEFT_BUTTON, OUTPUT_HEIGHT, PARENT_COLOUR, POPUP_COLOUR, centre_of, click_at,
    dispatch_both_for, dispatch_while, first_wrong_pixel, flipping_menu, hover_popup, menu_request,
    newest_geometry, on_output, open_parent, open_shadowed_parent, pixel_is, pressed_buttons,
    relative, shadowed_inset, start_popup_compositor,
};

const PARENT_SIZE: (u32, u32) = (200, 100);
const TALL_PARENT_SIZE: (u32, u32) = (200, 400);
const MENU_ORIGIN: (u32, u32) = (20, 30);
const MENU_SIZE: (u32, u32) = (80, 50);
const SETTLE_TIME: Duration = Duration::from_millis(150);

#[derive(Builder)]
struct TwoClients {
    lower_client: TestClient,
    lower_window: TestWindow,
    upper_client: TestClient,
    upper_window: TestWindow,
    lower_geometry: OutputRectangle,
    upper_geometry: OutputRectangle,
}

fn open_single(
    running: &RunningCompositor,
    size: (u32, u32),
) -> Option<(TestClient, TestWindow, OutputRectangle)> {
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let window = open_parent(&mut client, size).ok()?;
    let geometry = newest_geometry(running)?;
    Some((client, window, geometry))
}

fn open_two_clients(running: &RunningCompositor) -> Option<TwoClients> {
    let (lower_client, lower_window, lower_geometry) = open_single(running, PARENT_SIZE)?;
    let (upper_client, upper_window, upper_geometry) = open_single(running, PARENT_SIZE)?;
    Some(
        TwoClients::builder()
            .lower_client(lower_client)
            .lower_window(lower_window)
            .upper_client(upper_client)
            .upper_window(upper_window)
            .lower_geometry(lower_geometry)
            .upper_geometry(upper_geometry)
            .build(),
    )
}

fn click_upper_window(running: &RunningCompositor, scene: &mut TwoClients) -> Option<()> {
    click_at(running, centre_of(scene.upper_geometry)).ok()?;
    let window = &scene.upper_window;
    dispatch_while(&mut scene.upper_client, || {
        pressed_buttons(&window.pointer_events()).is_empty()
    })
    .ok()
}

fn click_inside_popup(
    running: &RunningCompositor,
    scene: &mut TwoClients,
    popup: &TestPopup,
) -> Option<()> {
    let area = on_output(scene.upper_geometry, relative(MENU_ORIGIN, MENU_SIZE))?;
    click_at(running, centre_of(area)).ok()?;
    dispatch_while(&mut scene.upper_client, || {
        pressed_buttons(&popup.pointer_events()).is_empty()
    })
    .ok()
}

fn click_outside_popup(
    running: &RunningCompositor,
    scene: &mut TwoClients,
    popup: &TestPopup,
) -> Option<()> {
    let lower = scene.lower_geometry;
    click_at(running, (f64::from(lower.x + 1), f64::from(lower.y + 1))).ok()?;
    dispatch_while(&mut scene.upper_client, || !popup.dismissed()).ok()?;
    dispatch_both_for(
        &mut scene.lower_client,
        &mut scene.upper_client,
        SETTLE_TIME,
    )
    .ok()
}

fn motion_reached(events: &[PointerEvent], (x, y): (f64, f64)) -> bool {
    events.contains(&PointerEvent::Motion { x, y })
}

#[test]
fn popup_is_positioned_by_positioner() {
    let running = start_popup_compositor("popup-positioned").expect("start headless compositor");
    let (_client, window, parent) =
        open_single(&running, PARENT_SIZE).expect("map the parent window");
    let request = PopupRequest::builder()
        .anchor_rectangle(relative((20, 10), (40, 20)))
        .size(120, 90)
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .build();
    let expected = relative((20, 30), (120, 90));

    let popup = window.open_popup(&request).expect("open the popup");
    let frame = running.render_frame().expect("render a frame");

    assert_eq!(
        popup.configured_rectangle(),
        Some(expected),
        "the popup must sit at the bottom left corner of its anchor rectangle and extend down and to the right"
    );
    let area = on_output(parent, expected).expect("place the popup on the output");
    assert_eq!(
        first_wrong_pixel(&frame, area, POPUP_COLOUR),
        None,
        "the popup colour must fill the popup rectangle {area:?}, also where it leaves the parent {parent:?}"
    );
    assert!(
        pixel_is(&frame, (parent.x, parent.y), PARENT_COLOUR),
        "the parent must stay visible where the popup does not cover it"
    );
}

#[test]
fn popup_flips_when_it_would_leave_the_output() {
    let running = start_popup_compositor("popup-flipped").expect("start headless compositor");
    let (_client, window, parent) =
        open_single(&running, TALL_PARENT_SIZE).expect("map the tall parent window");
    let anchor_top = parent.height - 20;
    let popup_height: i32 = 120;
    assert!(
        parent.y + parent.height + popup_height > OUTPUT_HEIGHT
            && parent.y + anchor_top - popup_height >= 0,
        "the popup must overflow the output below its anchor and fit above it: parent {parent:?}"
    );
    let request = PopupRequest::builder()
        .anchor_rectangle(relative((10, anchor_top.unsigned_abs()), (40, 20)))
        .size(100, popup_height.unsigned_abs())
        .anchor(Anchor::BottomLeft)
        .gravity(Gravity::BottomRight)
        .constraint_adjustment(ConstraintAdjustment::FlipY)
        .build();

    let popup = window.open_popup(&request).expect("open the popup");

    assert_eq!(
        popup.configured_rectangle(),
        Some(relative(
            (10, (anchor_top - popup_height).unsigned_abs()),
            (100, popup_height.unsigned_abs())
        )),
        "the popup must be configured above its anchor rectangle, its bottom edge on the anchor's top edge"
    );
}

#[test]
fn click_outside_dismisses_grabbing_popup() {
    let running = start_popup_compositor("popup-grab").expect("start headless compositor");
    let mut scene = open_two_clients(&running).expect("map a window for each client");
    let lower = scene.lower_geometry;
    assert!(
        lower.x < scene.upper_geometry.x && lower.y < scene.upper_geometry.y,
        "the lower window must show its top left corner: {lower:?}, {:?}",
        scene.upper_geometry
    );
    click_upper_window(&running, &mut scene).expect("click the upper window to obtain a serial");
    let popup = scene
        .upper_window
        .open_popup(&menu_request(true))
        .expect("open the grabbing popup");

    click_inside_popup(&running, &mut scene, &popup).expect("click inside the popup");

    assert_eq!(
        pressed_buttons(&popup.pointer_events()),
        vec![LEFT_BUTTON],
        "a click inside the grabbing popup must reach the popup"
    );
    assert!(
        !popup.dismissed(),
        "a click inside must not dismiss the popup"
    );
    click_outside_popup(&running, &mut scene, &popup).expect("click outside the popup");
    assert!(
        popup.dismissed(),
        "a click outside the grabbing popup must send popup_done"
    );
    assert_eq!(
        pressed_buttons(&scene.lower_window.pointer_events()),
        Vec::<u32>::new(),
        "the click that dismissed the popup must not reach the window under the cursor"
    );
}

#[test]
fn popup_is_drawn_above_its_parent_and_receives_pointer() {
    let running = start_popup_compositor("popup-above").expect("start headless compositor");
    let (mut client, window, parent) =
        open_single(&running, PARENT_SIZE).expect("map the parent window");
    let popup = window
        .open_popup(&menu_request(false))
        .expect("open the popup");
    let area =
        on_output(parent, relative(MENU_ORIGIN, MENU_SIZE)).expect("place the popup on the output");

    let frame = running.render_frame().expect("render a frame");
    running
        .move_pointer_to(f64::from(area.x + 5), f64::from(area.y + 7))
        .expect("point into the popup");
    running
        .move_pointer_to(f64::from(area.x + 9), f64::from(area.y + 11))
        .expect("move inside the popup");
    dispatch_while(&mut client, || {
        !motion_reached(&popup.pointer_events(), (9.0, 11.0))
    })
    .expect("dispatch pointer events");

    assert_eq!(
        first_wrong_pixel(&frame, area, POPUP_COLOUR),
        None,
        "the popup must cover its parent where they overlap: popup {area:?}, parent {parent:?}"
    );
    assert!(
        pixel_is(&frame, (parent.x, parent.y), PARENT_COLOUR),
        "the parent must stay visible outside the popup"
    );
    assert!(
        motion_reached(&popup.pointer_events(), (9.0, 11.0)),
        "pointer motion over the popup must reach the popup surface, got {:?}",
        popup.pointer_events()
    );
}

#[test]
fn popup_is_placed_from_the_parent_window_geometry() {
    let running =
        start_popup_compositor("popup-window-geometry").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect the client");
    let window = open_shadowed_parent(&mut client).expect("map the parent with a shadow");
    let surface = newest_geometry(&running).expect("find the parent surface");
    let geometry = on_output(surface, shadowed_inset()).expect("place the window geometry");
    let (flipping, flipped) = flipping_menu(surface).expect("fit a menu near the geometry edge");

    let popup = window
        .open_popup(&menu_request(false))
        .expect("open the menu");
    let flipping_popup = window
        .open_popup(&flipping)
        .expect("open the flipping menu");
    let area = on_output(geometry, relative(MENU_ORIGIN, MENU_SIZE)).expect("place the menu");
    let frame = running.render_frame().expect("render a frame");
    hover_popup(&running, &mut client, (&popup, area)).expect("move the pointer over the menu");

    assert_eq!(
        first_wrong_pixel(&frame, area, POPUP_COLOUR),
        None,
        "the menu must be drawn at {area:?}, from the window geometry {geometry:?} and not from the surface {surface:?}"
    );
    assert!(
        pixel_is(&frame, (area.x - 5, area.y - 5), PARENT_COLOUR),
        "the menu must not be shifted into the shadow"
    );
    assert!(
        motion_reached(&popup.pointer_events(), (9.0, 11.0)),
        "the menu must receive the pointer at its drawn place, got {:?}",
        popup.pointer_events()
    );
    assert_eq!(
        flipping_popup.configured_rectangle(),
        Some(flipped),
        "the menu overflows the output by the shadow width and must flip above its anchor"
    );
}
