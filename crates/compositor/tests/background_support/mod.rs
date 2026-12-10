use openlde_compositor::{Compositor, RunningCompositor};
use openlde_end_to_end_testing::{TestClient, runtime_directory};
use tempfile::TempDir;

pub type BackgroundDesktop = (TestClient, RunningCompositor, TempDir);

pub fn start_on_background(prefix: &str, colour: [u8; 4]) -> Option<BackgroundDesktop> {
    let runtime_directory = runtime_directory(prefix).ok()?;
    let running = Compositor::builder()
        .background_colour(colour)
        .runtime_directory(runtime_directory.path().to_path_buf())
        .socket_name("wayland")
        .build()
        .start_headless()
        .ok()?;
    let client = TestClient::connect(running.socket_path()).ok()?;
    Some((client, running, runtime_directory))
}
