mod pointer_support;
mod support;
mod temporary_compositor;

use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, OPEN_WINDOW_DEADLINE, PointerEvent, TestClient, TestClientError, TestWindow,
    WindowRequest,
};
use openlde_window_management::Rectangle;

use pointer_support::{CHILD_POSITION, WindowWithSubsurface};
use support::start_compositor;

const LEFT_BUTTON: u32 = 0x110;
const INSET: i32 = 4;

#[derive(Builder)]
struct OverlappingWindows {
    client: TestClient,
    lower: TestWindow,
    upper: TestWindow,
    lower_geometry: Rectangle,
    upper_geometry: Rectangle,
}

fn open_pointed_window(
    client: &mut TestClient,
    title: &str,
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Pointed")
        .width(200)
        .height(100)
        .colour(Colour::opaque(90, 60, 30))
        .build();
    client.open_window(&request)
}

fn geometries(running: &RunningCompositor) -> Result<Vec<Rectangle>, CompositorError> {
    running
        .window_list_snapshot()?
        .into_iter()
        .map(|record| {
            running
                .window_geometry(record.identifier)?
                .ok_or(CompositorError::Unavailable)
        })
        .collect()
}

fn open_overlapping_windows(running: &RunningCompositor) -> Option<OverlappingWindows> {
    let mut client = TestClient::connect(running.socket_path()).ok()?;
    let lower = open_pointed_window(&mut client, "Lower").ok()?;
    let upper = open_pointed_window(&mut client, "Upper").ok()?;
    let [lower_geometry, upper_geometry] = geometries(running).ok()?[..] else {
        return None;
    };
    assert!(
        lower_geometry.x + INSET < upper_geometry.x
            && lower_geometry.y + INSET + 1 < upper_geometry.y
            && upper_geometry.x + INSET < lower_geometry.x + lower_geometry.width
            && upper_geometry.y + INSET < lower_geometry.y + lower_geometry.height,
        "the test needs two windows that overlap partly"
    );
    Some(
        OverlappingWindows::builder()
            .client(client)
            .lower(lower)
            .upper(upper)
            .lower_geometry(lower_geometry)
            .upper_geometry(upper_geometry)
            .build(),
    )
}

fn move_into_corner(
    running: &RunningCompositor,
    geometry: Rectangle,
    (right, down): (i32, i32),
) -> Result<(), CompositorError> {
    running.move_pointer_to(f64::from(geometry.x + right), f64::from(geometry.y + down))
}

fn click(running: &RunningCompositor) -> Result<(), CompositorError> {
    running.press_pointer_button(LEFT_BUTTON)?;
    running.release_pointer_button(LEFT_BUTTON)
}

fn dispatch_while(
    client: &mut TestClient,
    waiting: impl Fn() -> bool,
) -> Result<(), TestClientError> {
    let started = Instant::now();
    while waiting() && started.elapsed() < OPEN_WINDOW_DEADLINE {
        client.dispatch_pending()?;
        sleep(Duration::from_millis(5));
    }
    Ok(())
}

fn button_events(window: &TestWindow) -> Vec<(u32, bool)> {
    window
        .pointer_events()
        .into_iter()
        .filter_map(|event| match event {
            PointerEvent::Button { button, pressed } => Some((button, pressed)),
            _ => None,
        })
        .collect()
}

#[test]
fn pointer_enter_reaches_surface_under_cursor() {
    let running = start_compositor("enter").expect("start headless compositor");
    let mut windows = open_overlapping_windows(&running).expect("map two overlapping windows");

    move_into_corner(&running, windows.lower_geometry, (INSET, INSET + 1))
        .expect("move the pointer over the lower window only");
    dispatch_while(&mut windows.client, || {
        windows.lower.pointer_events().is_empty()
    })
    .expect("dispatch pointer events");

    assert_eq!(
        windows.lower.pointer_events(),
        vec![PointerEvent::Enter {
            x: f64::from(INSET),
            y: f64::from(INSET + 1),
        }],
        "the window under the cursor did not receive an enter at surface-local coordinates"
    );
    assert_eq!(
        windows.upper.pointer_events(),
        Vec::new(),
        "a window that is not under the cursor received pointer events"
    );
}

#[test]
fn button_press_reaches_the_window_under_the_cursor() {
    let running = start_compositor("press").expect("start headless compositor");
    let mut windows = open_overlapping_windows(&running).expect("map two overlapping windows");
    let clicked = vec![(LEFT_BUTTON, true), (LEFT_BUTTON, false)];

    move_into_corner(&running, windows.upper_geometry, (INSET, INSET))
        .expect("move the pointer into the overlap");
    click(&running).expect("click in the overlap");
    dispatch_while(&mut windows.client, || {
        button_events(&windows.upper).len() < clicked.len()
    })
    .expect("dispatch pointer events");

    assert_eq!(
        button_events(&windows.upper),
        clicked,
        "the upper window did not receive the click where the windows overlap"
    );
    assert_eq!(
        button_events(&windows.lower),
        Vec::new(),
        "the lower window received a click where the upper window covers it"
    );

    move_into_corner(&running, windows.lower_geometry, (INSET, INSET))
        .expect("move the pointer over the lower window only");
    click(&running).expect("click on the lower window");
    dispatch_while(&mut windows.client, || {
        button_events(&windows.lower).len() < clicked.len()
    })
    .expect("dispatch pointer events");

    assert_eq!(
        button_events(&windows.lower),
        clicked,
        "the lower window did not receive the click outside the overlap"
    );
    assert_eq!(
        button_events(&windows.upper),
        clicked,
        "the upper window received a click outside its area"
    );
}

#[test]
fn subsurface_moved_away_and_back_in_one_flush_sends_both_transitions() {
    let running = start_compositor("one_flush").expect("start headless compositor");
    let mut scene = WindowWithSubsurface::open(&running).expect("map a window with a subsurface");
    move_into_corner(&running, scene.geometry, (30, 30)).expect("point at the subsurface");
    scene.settle(&running).expect("receive the enter");

    scene.move_child_to((100, 50));
    scene.move_child_to(CHILD_POSITION);
    scene.settle(&running).expect("receive the transitions");

    assert_eq!(
        scene.window.pointer_events(),
        vec![
            PointerEvent::Enter { x: 10.0, y: 10.0 },
            PointerEvent::Leave,
            PointerEvent::Enter { x: 30.0, y: 30.0 },
            PointerEvent::Leave,
            PointerEvent::Enter { x: 10.0, y: 10.0 },
        ],
        "each commit must move the pointer focus: off the subsurface and back onto it"
    );
}

#[test]
fn drag_after_a_subsurface_moves_reports_its_new_local_coordinates() {
    let running = start_compositor("moved_drag").expect("start headless compositor");
    let mut scene = WindowWithSubsurface::open(&running).expect("map a window with a subsurface");
    move_into_corner(&running, scene.geometry, (30, 30)).expect("point at the subsurface");
    running
        .press_pointer_button(LEFT_BUTTON)
        .expect("hold the button on the subsurface");
    scene.move_child_to((30, 25));
    scene.settle(&running).expect("apply the new position");

    move_into_corner(&running, scene.geometry, (250, 150)).expect("drag outside the window");
    scene.settle(&running).expect("receive the drag motion");

    assert_eq!(
        scene.window.pointer_events().last(),
        Some(&PointerEvent::Motion { x: 220.0, y: 125.0 }),
        "the drag must report coordinates relative to where the subsurface is now"
    );
}

#[test]
fn release_after_a_dragged_over_subsurface_moved_away_focuses_the_surface_under_the_pointer() {
    let running = start_compositor("moved_release").expect("start headless compositor");
    let mut scene = WindowWithSubsurface::open(&running).expect("map a window with a subsurface");
    move_into_corner(&running, scene.geometry, (100, 50)).expect("point at the parent");
    running
        .press_pointer_button(LEFT_BUTTON)
        .expect("hold the button on the parent");
    move_into_corner(&running, scene.geometry, (30, 30)).expect("drag over the subsurface");
    scene.settle(&running).expect("receive the drag motion");
    scene.move_child_to((120, 50));
    scene.settle(&running).expect("apply the new position");

    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release over the parent");
    scene.settle(&running).expect("receive the release");

    assert_eq!(
        button_events(&scene.window),
        vec![(LEFT_BUTTON, true), (LEFT_BUTTON, false)],
        "the window did not receive the press and the release"
    );
    let events = scene.window.pointer_events();
    let focus_change_after_release = events
        .iter()
        .skip_while(|event| !matches!(event, PointerEvent::Button { pressed: false, .. }))
        .filter(|event| matches!(event, PointerEvent::Enter { .. } | PointerEvent::Leave))
        .last();
    assert!(
        matches!(
            focus_change_after_release,
            None | Some(PointerEvent::Enter { x: 30.0, y: 30.0 })
        ),
        "the release must leave the focus on the parent under the pointer: {events:?}"
    );
}

#[test]
fn scroll_and_release_after_a_held_subsurface_moves_report_its_new_local_coordinates() {
    let running = start_compositor("moved_scroll").expect("start headless compositor");
    let mut scene = WindowWithSubsurface::open(&running).expect("map a window with a subsurface");
    scene
        .hold_button_at(&running, (30, 30))
        .expect("hold the button on the subsurface");
    scene.move_child_to((25, 25));
    scene.settle(&running).expect("apply the new position");

    running.scroll(0.0, 15.0).expect("scroll while holding");
    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the button");
    scene.settle(&running).expect("receive the events");

    let events = scene.window.pointer_events();
    let first = |wanted: fn(&PointerEvent) -> bool| events.iter().position(wanted);
    let moved = first(|event| *event == PointerEvent::Motion { x: 5.0, y: 5.0 });
    let scrolled = first(|event| matches!(event, PointerEvent::Axis { .. }));
    let released = first(|event| matches!(event, PointerEvent::Button { pressed: false, .. }));
    assert!(
        moved.is_some() && moved < scrolled && scrolled < released,
        "new local coordinates must arrive before the scroll and the release: {events:?}"
    );
}
