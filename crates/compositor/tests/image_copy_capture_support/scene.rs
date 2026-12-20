use std::fmt::Debug;

use openlde_compositor::CompositorError;
use openlde_end_to_end_testing::{TestClient, TestWindow};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::FailureReason;

use super::{BufferShape, CaptureClient, assert_capture_globals_advertised, assert_matches_render};
use crate::render_windows_support::open_coloured_window;
use crate::support::start_compositor;
use crate::temporary_compositor::TemporaryCompositor;

pub const LOWER_COLOUR: [u8; 4] = [200, 40, 60, 255];
pub const UPPER_COLOUR: [u8; 4] = [30, 180, 90, 255];

type Scene = (TemporaryCompositor, TestClient, [TestWindow; 2]);

pub fn start_scene(name: &str) -> Result<Scene, CompositorError> {
    let running = start_compositor(name)?;
    let mut client =
        TestClient::connect(running.socket_path()).map_err(|_| CompositorError::Unavailable)?;
    let lower = open_coloured_window(&mut client, LOWER_COLOUR)
        .map_err(|_| CompositorError::Unavailable)?;
    let upper = open_coloured_window(&mut client, UPPER_COLOUR)
        .map_err(|_| CompositorError::Unavailable)?;
    Ok((running, client, [lower, upper]))
}

pub fn assert_wrong_shape_fails_then_full_capture_succeeds(
    name: &str,
    wrong: fn(BufferShape) -> BufferShape,
    message: &str,
) -> Result<(), String> {
    let describe = |error: &dyn Debug| format!("{error:?}");
    let (running, probe, _windows) = start_scene(name).map_err(|error| describe(&error))?;
    assert_capture_globals_advertised(&probe);
    let mut capture =
        CaptureClient::connect(running.socket_path()).map_err(|error| describe(&error))?;
    let shape = capture
        .constraints()
        .full_shape()
        .ok_or("argb8888 or xrgb8888 must be offered")?;

    let failed = capture
        .capture(wrong(shape))
        .map_err(|error| describe(&error))?;

    assert_eq!(
        failed.failure(),
        Some(FailureReason::BufferConstraints),
        "{message}"
    );
    assert!(
        running.render_frame().is_ok(),
        "the compositor must keep running after a failed frame"
    );
    let retry = capture.capture(shape).map_err(|error| describe(&error))?;
    assert_matches_render(&running, &retry, shape.format);
    Ok(())
}
