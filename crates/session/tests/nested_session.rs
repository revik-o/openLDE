mod runtime_directory_support;

use std::fmt::Debug;
use std::fs::metadata;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_compositor::{CapturedFrame, Compositor, RunningCompositor, ToplevelSnapshot};
use openlde_end_to_end_testing::{
    Colour, NestedSession, OutputDescription, TestClient, TestClientError, TestWindow,
    WindowRequest,
};
use runtime_directory_support::temporary_runtime_directory;

const HOST_SOCKET: &str = "host";
const WINDOW_WIDTH: u32 = 200;
const WINDOW_HEIGHT: u32 = 100;
const WINDOW_RGB: [u8; 3] = [200, 40, 120];
const DRAW_TIMEOUT: Duration = Duration::from_secs(10);
const TERMINATE_TIMEOUT: Duration = Duration::from_secs(2);
const MATCHING_PERCENT: u64 = 90;

#[derive(Builder)]
struct Desktop {
    window: TestWindow,
    client: TestClient,
    session: NestedSession,
    host: RunningCompositor,
    socket_path: PathBuf,
}

fn is_socket(path: &Path) -> bool {
    metadata(path).is_ok_and(|metadata| metadata.file_type().is_socket())
}

fn failed<Failure: Debug>(step: &'static str) -> impl FnOnce(Failure) -> String {
    move |failure| format!("{step}: {failure:?}")
}

fn open_desktop(runtime_directory: &Path) -> Result<Desktop, String> {
    let host = Compositor::builder()
        .runtime_directory(runtime_directory.to_path_buf())
        .socket_name(HOST_SOCKET)
        .build()
        .start_headless()
        .map_err(failed("the headless host must start"))?;
    let session = NestedSession::builder()
        .binary(env!("CARGO_BIN_EXE_openlde"))
        .host_socket(runtime_directory.join(HOST_SOCKET))
        .runtime_directory(runtime_directory)
        .build()
        .start()
        .map_err(failed("the nested session must start"))?;
    let socket_path = runtime_directory.join(session.socket_name());
    if !is_socket(&socket_path) {
        return Err(format!(
            "the nested session must create its socket, {} is not a socket",
            socket_path.display()
        ));
    }
    let mut client =
        TestClient::connect(&socket_path).map_err(failed("the client must connect"))?;
    let window = open_test_window(&mut client).map_err(failed("the window must open"))?;
    Ok(Desktop::builder()
        .window(window)
        .client(client)
        .session(session)
        .host(host)
        .socket_path(socket_path)
        .build())
}

fn open_test_window(client: &mut TestClient) -> Result<TestWindow, TestClientError> {
    let [red, green, blue] = WINDOW_RGB;
    client.open_window(
        &WindowRequest::builder()
            .title("Smoke")
            .application_identifier("openlde.smoke")
            .width(WINDOW_WIDTH)
            .height(WINDOW_HEIGHT)
            .colour(Colour::opaque(red, green, blue))
            .opaque_buffer(true)
            .build(),
    )
}

fn matching_pixels(frame: &CapturedFrame) -> u64 {
    let [red, green, blue] = WINDOW_RGB;
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| frame.pixel_at(x, y) == Some([red, green, blue, 255]))
        .count()
        .try_into()
        .unwrap_or_default()
}

fn expected_pixels(desktop: &Desktop) -> Result<u64, String> {
    let host_window = desktop
        .host
        .toplevel_snapshots()
        .map_err(failed("the host must list its toplevels"))?
        .into_iter()
        .find(ToplevelSnapshot::is_mapped)
        .ok_or("the host must map the nested session window")?;
    let outputs = desktop
        .client
        .outputs()
        .map_err(failed("the nested session must list its outputs"))?;
    let (nested_width, nested_height) = outputs
        .first()
        .map(OutputDescription::logical_size)
        .ok_or("the nested session must advertise an output")?;
    let (host_width, host_height) = host_window.size();
    let horizontal = u64::from(WINDOW_WIDTH) * u64::try_from(host_width).unwrap_or_default()
        / u64::try_from(nested_width).unwrap_or(1).max(1);
    let vertical = u64::from(WINDOW_HEIGHT) * u64::try_from(host_height).unwrap_or_default()
        / u64::try_from(nested_height).unwrap_or(1).max(1);
    Ok(horizontal * vertical)
}

fn best_match_within(desktop: &mut Desktop, expected: u64, timeout: Duration) -> u64 {
    let deadline = Instant::now() + timeout;
    let mut best = 0;
    while Instant::now() < deadline && best * 100 < expected * MATCHING_PERCENT {
        desktop.window.request_frame_callback();
        let _ = desktop.client.dispatch_pending();
        best = desktop
            .host
            .render_frame()
            .map(|frame| matching_pixels(&frame))
            .unwrap_or_default()
            .max(best);
        sleep(Duration::from_millis(50));
    }
    best
}

#[test]
fn test_window_colour_reaches_the_host_frame() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    let expected = expected_pixels(&desktop).expect("scale the window to the host");

    let matched = best_match_within(&mut desktop, expected, DRAW_TIMEOUT);

    assert!(
        matched * 100 >= expected * MATCHING_PERCENT && expected > 0,
        "the host frame must contain at least {MATCHING_PERCENT} percent of the {expected} \
         expected pixels of colour {WINDOW_RGB:?}, found {matched}"
    );
    desktop.host.stop().unwrap();
}

#[test]
fn nested_session_quits_cleanly_with_a_window_open() {
    let runtime_directory = temporary_runtime_directory().unwrap();
    let mut desktop = open_desktop(runtime_directory.path()).expect("open the nested desktop");
    let started = Instant::now();

    let outcome = desktop.session.terminate().map(|status| status.code());

    assert!(
        matches!(outcome, Ok(Some(0))),
        "terminate must return exit code 0 with the window still open, got {outcome:?}"
    );
    assert!(
        started.elapsed() <= TERMINATE_TIMEOUT,
        "terminate must finish within {TERMINATE_TIMEOUT:?}, took {:?}",
        started.elapsed()
    );
    assert!(
        !desktop.socket_path.exists(),
        "the nested socket file {:?} must be gone after the session quit",
        desktop.socket_path
    );
    desktop.host.stop().unwrap();
}
