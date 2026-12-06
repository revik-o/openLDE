use std::fs::create_dir_all;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::{Compositor, CompositorError, RunningCompositor};
use openlde_configuration::KeyboardLayout;
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};

const KEY_CODE: u32 = 30;
const EVENT_TIMEOUT: Duration = Duration::from_secs(2);
const POLL_INTERVAL: Duration = Duration::from_millis(5);

fn start_with_layout(
    layout: KeyboardLayout,
    name: &str,
) -> Result<RunningCompositor, CompositorError> {
    let runtime_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    create_dir_all(&runtime_directory)
        .map_err(|_| CompositorError::Unavailable)
        .and_then(|()| {
            Compositor::builder()
                .runtime_directory(runtime_directory)
                .socket_name("wl")
                .keyboard_layout(layout)
                .build()
                .start_headless()
        })
}

fn open_typing_window(client: &mut TestClient) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title("Typing")
        .application_identifier("org.openlde.Typing")
        .width(200)
        .height(100)
        .colour(Colour::opaque(40, 80, 120))
        .build();
    client.open_window(&request)
}

fn dispatch_until(
    client: &mut TestClient,
    arrived: impl Fn(&TestClient) -> bool,
) -> Result<(), TestClientError> {
    let deadline = Instant::now() + EVENT_TIMEOUT;
    while !arrived(client) && Instant::now() < deadline {
        client.dispatch_pending()?;
        sleep(POLL_INTERVAL);
    }
    Ok(())
}

fn names_layout_group(keymap: &str, group: &str) -> bool {
    let quoted = format!("=\"{group}\";");
    keymap
        .lines()
        .map(str::trim)
        .any(|line| line.starts_with("name[") && line.ends_with(&quoted))
}

#[test]
fn focused_window_receives_key_press() {
    let running = start_with_layout(KeyboardLayout::default(), "key-press")
        .expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let earlier = open_typing_window(&mut client).expect("map the earlier window");
    let focused = open_typing_window(&mut client).expect("map the focused window");

    running.press_key(KEY_CODE).expect("press a key");
    running.release_key(KEY_CODE).expect("release the key");
    dispatch_until(&mut client, |_| focused.received_keys().len() >= 2)
        .expect("dispatch keyboard events");

    assert_eq!(
        focused.received_keys(),
        vec![(KEY_CODE, true), (KEY_CODE, false)],
        "the most recently mapped window did not receive the key press and release"
    );
    assert_eq!(
        earlier.received_keys(),
        Vec::new(),
        "a window without keyboard focus received keys"
    );
}

#[test]
fn keymap_layout_comes_from_configuration() {
    let layout = KeyboardLayout::builder().layout("de").build();
    let running = start_with_layout(layout, "keymap").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let _window = open_typing_window(&mut client).expect("map a window");

    dispatch_until(&mut client, |client| client.keymap_text().is_some())
        .expect("dispatch keyboard events");

    let keymap = client.keymap_text().unwrap_or_default();
    assert!(
        names_layout_group(&keymap, "German"),
        "the seat sent no keymap naming the de symbols as group German, keymap length {}",
        keymap.len()
    );
}
