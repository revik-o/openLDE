use std::ptr::NonNull;
use std::slice::from_raw_parts_mut;

use bon::Builder;
use smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer;
use smithay::reexports::wayland_server::protocol::wl_shm::Format;
use smithay::wayland::image_copy_capture::CaptureFailureReason;
use smithay::wayland::shm::{BufferData, with_buffer_contents_mut};

use crate::CapturedFrame;

const BYTES_PER_PIXEL: usize = 4;
const OPAQUE: u8 = u8::MAX;

type CopyResult = Result<(), CaptureFailureReason>;

#[derive(Builder)]
struct Placement {
    start: usize,
    end: usize,
    stride: usize,
    format: Format,
}

pub(crate) fn copy_into_buffer(buffer: &WlBuffer, frame: &CapturedFrame) -> CopyResult {
    with_buffer_contents_mut(buffer, |pointer, length, data| {
        let placement = place(data, frame)?;
        paint_pool((pointer, length), &placement, frame)
    })
    .map_err(|_| CaptureFailureReason::BufferConstraints)?
}

fn place(data: BufferData, frame: &CapturedFrame) -> Result<Placement, CaptureFailureReason> {
    let invalid = CaptureFailureReason::BufferConstraints;
    let width = usize::try_from(frame.width()).map_err(|_| invalid)?;
    let height = usize::try_from(frame.height()).map_err(|_| invalid)?;
    let stride = usize::try_from(data.stride).map_err(|_| invalid)?;
    let start = usize::try_from(data.offset).map_err(|_| invalid)?;
    let fits = [
        matches!(data.format, Format::Argb8888 | Format::Xrgb8888),
        i64::from(data.width) == i64::from(frame.width()),
        i64::from(data.height) == i64::from(frame.height()),
        stride >= width.saturating_mul(BYTES_PER_PIXEL),
    ];
    if fits.contains(&false) {
        return Err(invalid);
    }
    let end = stride
        .checked_mul(height)
        .and_then(|bytes| start.checked_add(bytes))
        .ok_or(invalid)?;
    Ok(Placement::builder()
        .start(start)
        .end(end)
        .stride(stride)
        .format(data.format)
        .build())
}

fn paint(region: &mut [u8], placement: &Placement, frame: &CapturedFrame) {
    let keep_alpha = placement.format == Format::Argb8888;
    region
        .chunks_mut(placement.stride.max(1))
        .zip(frame.rows())
        .for_each(|(destination, source)| {
            let (targets, _) = destination.as_chunks_mut::<BYTES_PER_PIXEL>();
            let (pixels, _) = source.as_chunks::<BYTES_PER_PIXEL>();
            targets
                .iter_mut()
                .zip(pixels)
                .for_each(|(target, pixel)| swizzle(target, *pixel, keep_alpha));
        });
}

fn swizzle(target: &mut [u8; BYTES_PER_PIXEL], pixel: [u8; BYTES_PER_PIXEL], keep_alpha: bool) {
    let [red, green, blue, alpha] = pixel;
    *target = [blue, green, red, if keep_alpha { alpha } else { OPAQUE }];
}

#[expect(
    unsafe_code,
    reason = "ADR-0054: Smithay hands out the shm pool only as a raw pointer and length; this is the single place that turns it into a slice, used only inside this call after the placement is checked against the length"
)]
fn paint_pool(
    (pointer, length): (*mut u8, usize),
    placement: &Placement,
    frame: &CapturedFrame,
) -> CopyResult {
    let invalid = CaptureFailureReason::BufferConstraints;
    let start = NonNull::new(pointer).ok_or(invalid)?;
    let pool = unsafe { from_raw_parts_mut(start.as_ptr(), length) };
    let region = pool
        .get_mut(placement.start..placement.end)
        .ok_or(invalid)?;
    paint(region, placement, frame);
    Ok(())
}
