mod client_support;
mod support;
mod temporary_compositor;

use std::sync::mpsc::{RecvTimeoutError, channel as reply_channel};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use client_support::exchange_with_compositor;
use openlde_compositor::{CompositorError, FrameFailures};
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};
use openlde_window_management::OutputIdentifier;
use smithay::reexports::calloop::channel::channel;
use support::start_compositor;
use temporary_compositor::TemporaryCompositor;

const SCREEN: u64 = 0;
const TRANSIENT_FAILURES: u32 = 2;
const ENDLESS_FAILURES: u32 = 1000;
const RETRY_DEADLINE: Duration = Duration::from_secs(5);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

type Desktop = (TemporaryCompositor, TestClient, TestWindow);

fn open_window(client: &mut TestClient) -> Result<TestWindow, TestClientError> {
    let request = WindowRequest::builder()
        .title("Retried")
        .application_identifier("org.openlde.Retried")
        .width(200)
        .height(100)
        .colour(Colour::opaque(30, 90, 60))
        .opaque_buffer(true)
        .build();
    client.open_window(&request)
}

fn desktop(name: &str) -> Result<Desktop, CompositorError> {
    let running = start_compositor(name)?;
    let mut client =
        TestClient::connect(running.socket_path()).map_err(|_| CompositorError::Unavailable)?;
    let window = open_window(&mut client).map_err(|_| CompositorError::Unavailable)?;
    Ok((running, client, window))
}

fn failures_survived() -> u32 {
    let mut failures = FrameFailures::default();
    (0..ENDLESS_FAILURES)
        .map_while(|count| failures.failed().then_some(count + 1))
        .last()
        .unwrap_or_default()
}

fn present_with_failures(
    (running, client, window): &mut Desktop,
    failures: u32,
) -> Result<(), CompositorError> {
    window.request_frame_callback();
    exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)?;
    let screen = OutputIdentifier::new(SCREEN);
    running.fail_frames(screen, failures)?;
    running.present_output(screen)?;
    exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)
}

fn callback_at_once_and_after_retries(
    desktop: &mut Desktop,
    failures: u32,
) -> Result<(bool, bool), CompositorError> {
    present_with_failures(desktop, failures)?;
    let (_, client, window) = desktop;
    let at_once = window.frame_callback_done();
    let deadline = Instant::now() + RETRY_DEADLINE;
    while !window.frame_callback_done() && Instant::now() < deadline {
        sleep(POLL_INTERVAL);
        exchange_with_compositor(client).map_err(|_| CompositorError::Unavailable)?;
    }
    Ok((at_once, window.frame_callback_done()))
}

fn how_it_ended(
    running: TemporaryCompositor,
) -> Result<Result<(), CompositorError>, RecvTimeoutError> {
    let (outcome_sender, outcome) = reply_channel();
    let (never_shut_down, shutdown) = channel::<()>();
    spawn(move || {
        let ended = {
            let compositor = running;
            compositor.running.run_until(shutdown)
        };
        outcome_sender.send(ended)
    });
    let ended = outcome.recv_timeout(RETRY_DEADLINE);
    drop(never_shut_down);
    ended
}

#[test]
fn transient_render_failure_is_retried_and_the_frame_drawn() {
    let mut desktop = desktop("retry-transient").expect("start a compositor with a window");

    let drawn = callback_at_once_and_after_retries(&mut desktop, TRANSIENT_FAILURES)
        .expect("present a screen whose render fails for a while");

    assert_eq!(
        drawn,
        (false, true),
        "(drawn by the failed render, drawn by a retry without another present)"
    );
}

#[test]
fn drawn_frame_clears_the_earlier_render_failures() {
    let mut desktop = desktop("retry-cleared").expect("start a compositor with a window");
    let limit = failures_survived();

    let first = callback_at_once_and_after_retries(&mut desktop, limit)
        .expect("fail as often as the policy retries");
    let second = callback_at_once_and_after_retries(&mut desktop, limit)
        .expect("fail as often again after a drawn frame");

    assert_eq!(
        [first, second],
        [(false, true); 2],
        "(drawn at once, drawn after retries) for {limit} failures, twice in a row"
    );
}

#[test]
fn repeated_render_failures_stop_the_compositor() {
    let mut desktop = desktop("retry-given-up").expect("start a compositor with a window");
    present_with_failures(&mut desktop, failures_survived() + 1)
        .expect("the first failed render must only schedule a retry");
    let (running, _client, _window) = desktop;

    let ended = how_it_ended(running);

    assert!(
        matches!(ended, Ok(Err(CompositorError::Unavailable))),
        "one failure more than the policy retries must end the compositor with an error: {ended:?}"
    );
}
