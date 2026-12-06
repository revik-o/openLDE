mod support;

use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, PointerEvent, TestClient, TestClientError, TestWindow, WindowRequest,
};
use openlde_window_management::Rectangle;

use support::start_compositor;

const LEFT_BUTTON: u32 = 0x110;
const EVENT_TIMEOUT: Duration = Duration::from_secs(2);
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
    while waiting() && started.elapsed() < EVENT_TIMEOUT {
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
