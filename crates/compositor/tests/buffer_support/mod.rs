use std::error::Error;
use std::os::fd::AsFd;

use tempfile::tempfile;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Dispatch, QueueHandle};

pub fn attach_buffer<Events>(
    (shared_memory, surface): (&WlShm, &WlSurface),
    handle: &QueueHandle<Events>,
    (width, height): (i32, i32),
) -> Result<(), Box<dyn Error>>
where
    Events: Dispatch<WlShmPool, ()> + Dispatch<WlBuffer, ()> + 'static,
{
    let stride = width * 4;
    let backing = tempfile()?;
    backing.set_len(u64::try_from(stride * height)?)?;
    let pool = shared_memory.create_pool(backing.as_fd(), stride * height, handle, ());
    let format = Format::Argb8888;
    let buffer = pool.create_buffer(0, width, height, stride, format, handle, ());
    pool.destroy();
    surface.attach(Some(&buffer), 0, 0);
    surface.damage(0, 0, width, height);
    Ok(())
}
