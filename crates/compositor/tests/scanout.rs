mod registry_support;
#[expect(dead_code, reason = "this test binary never waits for frame callbacks")]
mod scanout_support;
mod screens_support;
mod temporary_compositor;
mod temporary_compositor_stop;

use std::iter::repeat_with;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::OPEN_WINDOW_DEADLINE;

use scanout_support::{ScanoutClient, screen_identifier, start_one_screen};

const TITLE: &str = "Scanout";
const POLL_INTERVAL: Duration = Duration::from_millis(5);

fn candidate_of(running: &RunningCompositor) -> Option<String> {
    running
        .scanout_candidate(screen_identifier())
        .ok()
        .flatten()
}

fn await_candidate(running: &RunningCompositor, wanted: Option<&str>) -> Option<String> {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    repeat_with(|| {
        sleep(POLL_INTERVAL);
        candidate_of(running)
    })
    .find(|candidate| candidate.as_deref() == wanted || Instant::now() >= deadline)
    .flatten()
}
#[test]
fn fullscreen_dmabuf_window_is_assigned_to_the_primary_plane() {
    let running = start_one_screen("scanout-primary-plane").expect("start one screen");
    let mut client =
        ScanoutClient::open(running.socket_path(), TITLE).expect("map a window with a dmabuf");
    let buffer_created = client.has_buffer();
    let before = await_candidate(&running, None);

    client.set_fullscreen(true).expect("ask for fullscreen");
    let during = await_candidate(&running, Some(TITLE));
    client.set_fullscreen(false).expect("leave fullscreen");
    let after = await_candidate(&running, None);

    assert_eq!(
        (buffer_created, before, during, after),
        (true, None, Some(TITLE.to_owned()), None),
        "(the headless compositor created the screen sized linear dmabuf buffer, scanout candidate of the only screen before fullscreen, while the window is fullscreen with a screen sized linear dmabuf buffer, after unset_fullscreen): only the fullscreen window may be offered to the primary plane"
    );
    running.stop().expect("stop compositor");
}
