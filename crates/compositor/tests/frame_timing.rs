mod support;

use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, PresentationFeedback, TestClient, TestClientError, TestWindow, WindowRequest,
};
use openlde_window_management::Rectangle;
use support::start_compositor;

const FRAME_DEADLINE: Duration = Duration::from_secs(1);
const FRAME_INTERVAL: Duration = Duration::from_millis(16);

fn open_window(
    client: &mut TestClient,
    size: (u32, u32),
    opaque_buffer: bool,
) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title("Timed")
        .application_identifier("org.openlde.Timed")
        .width(size.0)
        .height(size.1)
        .colour(Colour::opaque(90, 60, 30))
        .opaque_buffer(opaque_buffer)
        .build();
    client.open_window(&request)
}

fn open_sized_window(
    client: &mut TestClient,
    width: u32,
    height: u32,
) -> Result<TestWindow, TestClientError> {
    open_window(client, (width, height), false)
}

fn exchange_with_compositor(client: &mut TestClient) -> Result<(), TestClientError> {
    client.global_interfaces()?;
    client.dispatch_pending()
}

fn render_until(
    running: &RunningCompositor,
    client: &mut TestClient,
    arrived: impl Fn() -> bool,
) -> Result<(), CompositorError> {
    let deadline = Instant::now() + FRAME_DEADLINE;
    while !arrived() && Instant::now() < deadline {
        running.render_frame()?;
        exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)?;
        sleep(FRAME_INTERVAL);
    }
    Ok(())
}

fn listed_geometries(running: &RunningCompositor) -> Result<Vec<Rectangle>, CompositorError> {
    running
        .window_list_snapshot()?
        .iter()
        .filter_map(|record| running.window_geometry(record.identifier).transpose())
        .collect()
}

fn covers(upper: Rectangle, lower: Rectangle) -> bool {
    upper.x <= lower.x
        && upper.y <= lower.y
        && upper.x + upper.width >= lower.x + lower.width
        && upper.y + upper.height >= lower.y + lower.height
}

#[test]
fn frame_callback_fires_after_render() {
    let running = start_compositor("frame-callback").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let window = open_sized_window(&mut client, 200, 100).expect("map a window");

    window.request_frame_callback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commit");
    let done_before_render = window.frame_callback_done();
    render_until(&running, &mut client, || window.frame_callback_done()).expect("render frames");

    assert!(
        !done_before_render,
        "the frame callback fired before any frame was rendered"
    );
    assert!(
        window.frame_callback_done(),
        "the mapped window received no frame callback done after render_frame"
    );
}

#[test]
fn presentation_feedback_reports_presented() {
    let running = start_compositor("presentation").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let window = open_sized_window(&mut client, 200, 100).expect("map a window");

    window.request_presentation_feedback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commit");
    let feedback_before_render = window.presentation_feedback();
    render_until(&running, &mut client, || {
        window.presentation_feedback().is_some()
    })
    .expect("render frames");

    assert_eq!(
        feedback_before_render, None,
        "presentation feedback arrived before any frame was rendered"
    );
    let feedback = window.presentation_feedback();
    assert!(
        matches!(
            feedback,
            Some(PresentationFeedback::Presented {
                refresh_nanoseconds: 16_666_666..=16_666_667
            })
        ),
        "the rendered frame must report Presented with the 60 Hz refresh, got {feedback:?}"
    );
}

#[test]
fn hidden_window_frame_callback_is_not_starved() {
    let running = start_compositor("hidden-callback").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let hidden = open_sized_window(&mut client, 200, 100).expect("map the lower window");
    let _covering =
        open_window(&mut client, (400, 300), true).expect("map the opaque covering window");
    let geometries = listed_geometries(&running).expect("read the window geometries");
    assert!(
        matches!(geometries.as_slice(), [lower, upper] if covers(*upper, *lower)),
        "the upper window must cover the lower window entirely, bottom to top {geometries:?}"
    );

    hidden.request_frame_callback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commit");
    render_until(&running, &mut client, || hidden.frame_callback_done()).expect("render frames");

    assert!(
        hidden.frame_callback_done(),
        "the covered window received no frame callback within one second of render_frame calls"
    );
}
