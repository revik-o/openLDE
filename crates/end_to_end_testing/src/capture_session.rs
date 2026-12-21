use std::io::Error as InputOutputError;
use std::os::unix::fs::FileExt;
use std::time::Instant;

use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_output::WlOutput;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_protocols::ext::image_capture_source::v1::client::ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1;
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_manager_v1::{
    ExtImageCopyCaptureManagerV1, Options,
};
use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_session_v1::ExtImageCopyCaptureSessionV1;

use crate::ImageBuffer;
use crate::capture_state::CaptureState;
use crate::captured_pixels::rgba_from_shared_memory;
use crate::colour::Colour;
use crate::connection_wait::ClientConnection;
use crate::object_queue::ObjectQueue;
use crate::registry_watch::RegistryWatch;
use crate::shared_memory_buffer::SharedMemoryBuffer;
use crate::test_client_error::TestClientError;

const BYTES_PER_PIXEL: i32 = 4;

pub(crate) fn capture_output(
    (connection, registry_watch): (&ClientConnection, &RegistryWatch),
    output_global: u32,
    deadline: Instant,
) -> Result<ImageBuffer, TestClientError> {
    let mut queue = ObjectQueue::new(connection, CaptureState::builder().build());
    let handle = queue.handle();
    let output: WlOutput = registry_watch
        .registry()
        .bind(output_global, 1, &handle, ());
    let shared_memory: WlShm = registry_watch
        .bind(&handle, 1..=1)
        .map_err(TestClientError::Binding)?;
    let sources: ExtOutputImageCaptureSourceManagerV1 = registry_watch
        .bind(&handle, 1..=1)
        .map_err(TestClientError::Binding)?;
    let copier: ExtImageCopyCaptureManagerV1 = registry_watch
        .bind(&handle, 1..=1)
        .map_err(TestClientError::Binding)?;
    let source = sources.create_source(&output, &handle, ());
    let session = copier.create_session(&source, Options::empty(), &handle, ());
    let image = queue
        .wait_until(Some(deadline), |state| Ok(state.constraints_done))
        .and_then(|()| copy_frame(&mut queue, (&shared_memory, &session), deadline));
    session.destroy();
    source.destroy();
    sources.destroy();
    copier.destroy();
    image
}

fn copy_frame(
    queue: &mut ObjectQueue<CaptureState>,
    (shared_memory, session): (&WlShm, &ExtImageCopyCaptureSessionV1),
    deadline: Instant,
) -> Result<ImageBuffer, TestClientError> {
    let (width, height, format) = queue.state().shape()?;
    let memory = SharedMemoryBuffer::builder()
        .width(width)
        .height(height)
        .colour(Colour::opaque(0, 0, 0))
        .build()?;
    let buffer = create_buffer(&memory, (queue, shared_memory), format)?;
    let (signed_width, signed_height) = memory.signed_dimensions()?;
    let frame = session.create_frame(&queue.handle(), ());
    frame.attach_buffer(&buffer);
    frame.damage_buffer(0, 0, signed_width, signed_height);
    frame.capture();
    let finished = queue.wait_until(Some(deadline), |state| Ok(state.finish.is_some()));
    frame.destroy();
    buffer.destroy();
    finished?;
    queue
        .state()
        .finish
        .ok_or(TestClientError::InvalidDimensions)?
        .map_err(|reason| {
            TestClientError::InputOutput(InputOutputError::other(format!(
                "the compositor failed the capture: {reason:?}"
            )))
        })?;
    read_image(&memory, (width, height, format))
}

fn create_buffer(
    memory: &SharedMemoryBuffer,
    (queue, shared_memory): (&ObjectQueue<CaptureState>, &WlShm),
    format: Format,
) -> Result<WlBuffer, TestClientError> {
    let (width, height) = memory.signed_dimensions()?;
    let stride = width
        .checked_mul(BYTES_PER_PIXEL)
        .ok_or(TestClientError::InvalidDimensions)?;
    let length = stride
        .checked_mul(height)
        .ok_or(TestClientError::InvalidDimensions)?;
    let handle = queue.handle();
    let pool = shared_memory.create_pool(memory.descriptor(), length, &handle, ());
    let buffer = pool.create_buffer(0, width, height, stride, format, &handle, ());
    pool.destroy();
    Ok(buffer)
}

fn read_image(
    memory: &SharedMemoryBuffer,
    (width, height, format): (u32, u32, Format),
) -> Result<ImageBuffer, TestClientError> {
    let length = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(4))
        .and_then(|bytes| usize::try_from(bytes).ok())
        .ok_or(TestClientError::InvalidDimensions)?;
    let mut bytes = vec![0; length];
    memory
        .file
        .read_exact_at(&mut bytes, 0)
        .map_err(TestClientError::InputOutput)?;
    ImageBuffer::from_rgba(width, height, rgba_from_shared_memory(&bytes, format))
        .map_err(|_| TestClientError::InvalidDimensions)
}
