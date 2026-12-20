use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::TestClient;
use wayland_client::protocol::wl_shm::Format;

use super::{FrameOutcome, first_difference};

const CAPTURE_GLOBALS: [&str; 4] = [
    "wl_output",
    "wl_shm",
    "ext_output_image_capture_source_manager_v1",
    "ext_image_copy_capture_manager_v1",
];

pub fn assert_capture_globals_advertised(client: &TestClient) {
    let advertised = client.global_interfaces().unwrap_or_default();
    let missing: Vec<&str> = CAPTURE_GLOBALS
        .into_iter()
        .filter(|name| !advertised.iter().any(|global| global == name))
        .collect();
    assert_eq!(
        missing,
        Vec::<&str>::new(),
        "the compositor must advertise the capture globals"
    );
}

pub fn assert_matches_render(running: &RunningCompositor, outcome: &FrameOutcome, format: Format) {
    assert_eq!(
        outcome.failure(),
        None,
        "a correctly sized capture must end with ready"
    );
    let rendered = running.render_frame().ok();
    assert!(rendered.is_some(), "the output must render a frame");
    assert!(
        outcome.ready_bytes().is_some(),
        "a ready frame carries the copied bytes"
    );
    let (Some(rendered), Some(bytes)) = (rendered, outcome.ready_bytes()) else {
        return;
    };
    assert_eq!(
        u32::try_from(bytes.len()).ok(),
        Some(rendered.width() * rendered.height() * 4),
        "the buffer must hold {} x {} pixels of four bytes",
        rendered.width(),
        rendered.height()
    );
    assert_eq!(
        first_difference(&rendered, bytes, format),
        None,
        "every captured pixel must equal the rendered pixel (x, y, rendered, captured)"
    );
}
