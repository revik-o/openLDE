mod client_support;
mod support;
mod temporary_compositor;

use std::thread::sleep;
use std::time::Duration;

use client_support::exchange_with_compositor;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{Colour, TestClient, TestWindow, WindowRequest};
use support::start_compositor;

const SYNCOBJ_MANAGER: &str = "wp_linux_drm_syncobj_manager_v1";
const ROUND_LIMIT: usize = 60;
const ROUND_PAUSE: Duration = Duration::from_millis(16);

fn frame_callback_arrives(
    running: &RunningCompositor,
    client: &mut TestClient,
    window: &TestWindow,
) -> bool {
    (0..ROUND_LIMIT).any(|_| {
        let rendered = running.render_frame().is_ok() && exchange_with_compositor(client).is_ok();
        sleep(ROUND_PAUSE);
        rendered && window.frame_callback_done()
    })
}

#[test]
fn syncobj_global_is_advertised_when_the_device_supports_it() {
    let running = start_compositor("syncobj-headless").expect("start headless compositor");
    let mut client = TestClient::connect(running.socket_path()).expect("connect a client");
    let request = WindowRequest::builder()
        .title("Synchronised")
        .application_identifier("org.openlde.Synchronised")
        .width(200)
        .height(100)
        .colour(Colour::opaque(30, 90, 60))
        .build();

    let globals = client.global_interfaces().expect("list the globals");
    let window = client.open_window(&request).expect("map a window");
    window.request_frame_callback();
    exchange_with_compositor(&mut client).expect("let the compositor process the commit");
    let arrived = frame_callback_arrives(&running, &mut client, &window);

    assert!(
        !globals.iter().any(|global| global == SYNCOBJ_MANAGER),
        "a headless compositor has no DRM device and must not advertise {SYNCOBJ_MANAGER}"
    );
    assert!(
        arrived,
        "the window committed on the headless compositor received no frame callback done"
    );
}
