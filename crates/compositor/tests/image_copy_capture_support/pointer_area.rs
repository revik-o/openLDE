use super::{CaptureClient, count_rgb_in_area, rgb};

pub fn captured_pointer_pixels(
    capture: &mut CaptureClient,
    (corner, edge): ((u32, u32), u32),
    wanted: [u8; 4],
) -> Option<usize> {
    let shape = capture.constraints().full_shape()?;
    let outcome = capture.capture(shape).ok()?;
    let bytes = outcome.ready_bytes()?;
    Some(count_rgb_in_area(
        bytes,
        (shape.width, corner.0, corner.1),
        (edge, rgb(wanted)),
    ))
}
