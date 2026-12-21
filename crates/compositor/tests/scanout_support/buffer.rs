use std::error::Error;
use std::iter::repeat_with;
use std::os::fd::AsFd;
use std::thread::sleep;
use std::time::Duration;

use smithay::backend::allocator::Fourcc;
use tempfile::tempfile_in;
use wayland_client::EventQueue;
use wayland_client::QueueHandle;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::Flags, zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};

use super::client_events::ClientEvents;
use super::screen::{SCREEN_HEIGHT, SCREEN_WIDTH};

const BYTES_PER_PIXEL: u32 = 4;
const LINEAR_MODIFIER_HIGH: u32 = 0;
const LINEAR_MODIFIER_LOW: u32 = 0;
const ANSWER_ATTEMPTS: usize = 200;
const ANSWER_POLL_INTERVAL: Duration = Duration::from_millis(10);

pub fn create_screen_sized_buffer(
    dmabuf: &ZwpLinuxDmabufV1,
    handle: &QueueHandle<ClientEvents>,
) -> Result<(), Box<dyn Error>> {
    let stride = SCREEN_WIDTH * BYTES_PER_PIXEL;
    let plane = tempfile_in(env!("CARGO_TARGET_TMPDIR"))?;
    plane.set_len(u64::from(stride) * u64::from(SCREEN_HEIGHT))?;
    let parameters = dmabuf.create_params(handle, ());
    parameters.add(
        plane.as_fd(),
        0,
        0,
        stride,
        LINEAR_MODIFIER_HIGH,
        LINEAR_MODIFIER_LOW,
    );
    parameters.create(
        SCREEN_WIDTH.cast_signed(),
        SCREEN_HEIGHT.cast_signed(),
        Fourcc::Xrgb8888 as u32,
        Flags::empty(),
    );
    Ok(())
}

pub fn await_buffer(
    queue: &mut EventQueue<ClientEvents>,
    events: &mut ClientEvents,
) -> Option<WlBuffer> {
    repeat_with(|| {
        sleep(ANSWER_POLL_INTERVAL);
        queue
            .roundtrip(events)
            .ok()
            .and_then(|_| events.buffer.take())
    })
    .take(ANSWER_ATTEMPTS)
    .flatten()
    .next()
}
