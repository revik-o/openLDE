mod support;
mod temporary_compositor;

use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, OPEN_WINDOW_DEADLINE, TestClient, TestClientError, TestWindow, WindowRequest,
};
use support::start_compositor;

const KEY_CODE: u32 = 30;
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const DISPATCH_ATTEMPTS: usize = 400;
const DISPATCH_INTERVAL: Duration = Duration::from_millis(5);
const PAUSED_RENDER_ATTEMPTS: usize = 10;
const CONTROL_KEY_CODE: u32 = 29;
const ALT_KEY_CODE: u32 = 56;
const F3_KEY_CODE: u32 = 61;

fn open_window(client: &mut TestClient, title: &str) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Paused")
        .width(200)
        .height(100)
        .colour(Colour::opaque(30, 90, 60))
        .opaque_buffer(false)
        .build();
    client.open_window(&request)
}

fn exchange_with_compositor(client: &mut TestClient) -> Result<(), TestClientError> {
    client
        .global_interfaces()
        .and_then(|_| client.dispatch_pending())
}

fn render_once(
    running: &RunningCompositor,
    client: &mut TestClient,
) -> Result<(), CompositorError> {
    running.render_frame()?;
    exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)?;
    sleep(FRAME_INTERVAL);
    Ok(())
}

fn render_until(
    running: &RunningCompositor,
    client: &mut TestClient,
    arrived: impl Fn() -> bool,
) -> Result<(), CompositorError> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    while !arrived() && Instant::now() < deadline {
        render_once(running, client)?;
    }
    Ok(())
}

fn dispatch_until(
    client: &mut TestClient,
    arrived: impl Fn(&TestClient) -> bool,
) -> Result<(), TestClientError> {
    for _ in 0..DISPATCH_ATTEMPTS {
        if arrived(client) {
            break;
        }
        exchange_with_compositor(client)?;
        sleep(DISPATCH_INTERVAL);
    }
    Ok(())
}

fn window_layout(running: &RunningCompositor) -> Result<String, CompositorError> {
    let records = running.window_list_snapshot()?;
    let geometries = records
        .iter()
        .map(|record| running.window_geometry(record.identifier))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(format!("{records:?} {geometries:?}"))
}

fn pause_and_render(
    running: &RunningCompositor,
    client: &mut TestClient,
    focused: &TestWindow,
) -> Result<(), CompositorError> {
    let leaves_before = client.keyboard_leave_count();
    running.pause_session()?;
    dispatch_until(client, |client| {
        client.keyboard_leave_count() > leaves_before || focused.received_keys().len() > 1
    })
    .map_err(|_| CompositorError::Unavailable)?;
    focused.request_frame_callback();
    exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)?;
    (0..PAUSED_RENDER_ATTEMPTS).try_for_each(|_| render_once(running, client))
}

#[test]
fn paused_session_stops_rendering_and_resumes_on_activation() {
    let running = start_compositor("session-pause").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let lower = open_window(&mut client, "Lower").expect("map the lower window");
    let focused = open_window(&mut client, "Focused").expect("map the focused window");
    running.press_key(KEY_CODE).expect("hold a key down");
    dispatch_until(&mut client, |_| focused.received_keys().len() == 1)
        .expect("dispatch the key press");
    let layout_before = window_layout(&running).expect("read the window layout");
    let leaves_before = client.keyboard_leave_count();

    pause_and_render(&running, &mut client, &focused).expect("pause and render");

    let released = focused.received_keys().contains(&(KEY_CODE, false))
        || client.keyboard_leave_count() > leaves_before;
    assert!(
        released,
        "the held key was neither released nor taken away by wl_keyboard.leave when the session paused, keys {:?}",
        focused.received_keys()
    );
    assert!(
        !focused.frame_callback_done(),
        "a committing client received a frame callback while the session was paused"
    );

    running.activate_session().expect("activate the session");
    render_until(&running, &mut client, || focused.frame_callback_done())
        .expect("render after activation");

    assert!(
        focused.frame_callback_done(),
        "no frame callback arrived after the session was activated"
    );
    assert_eq!(
        window_layout(&running).expect("read the window layout"),
        layout_before,
        "the window list or stacking changed across pause and activation"
    );
    assert_eq!(
        lower.received_keys(),
        Vec::new(),
        "the unfocused window received keys"
    );
}

#[test]
fn virtual_terminal_shortcut_is_not_sent_to_clients() {
    let running = start_compositor("session-shortcut").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let focused = open_window(&mut client, "Focused").expect("map the focused window");
    running.press_key(CONTROL_KEY_CODE).expect("hold control");
    running.press_key(ALT_KEY_CODE).expect("hold alt");
    running.press_key(F3_KEY_CODE).expect("press F3");
    running.release_key(F3_KEY_CODE).expect("release F3");
    running.release_key(ALT_KEY_CODE).expect("release alt");
    running
        .release_key(CONTROL_KEY_CODE)
        .expect("release control");
    running.press_key(KEY_CODE).expect("press the marker key");
    dispatch_until(&mut client, |_| {
        focused.received_keys().contains(&(KEY_CODE, true))
    })
    .expect("dispatch the key events");

    let keys = focused.received_keys();

    assert!(
        keys.contains(&(KEY_CODE, true)),
        "the marker key never arrived, so the check below proves nothing, keys {keys:?}"
    );
    assert!(
        keys.iter().all(|(keycode, _)| *keycode != F3_KEY_CODE),
        "Ctrl+Alt+F3 reached the focused client as F3 or its release, keys {keys:?}"
    );
}
