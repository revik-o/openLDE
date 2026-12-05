use wayland_client::delegate_noop;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::WlSurface;

use crate::window_dispatch::WindowDispatch;

pub(crate) struct ClientEvents;

macro_rules! ignore_buffer_and_surface_events {
    ($state:ty) => {
        delegate_noop!($state: ignore WlBuffer);
        delegate_noop!($state: ignore WlCompositor);
        delegate_noop!($state: ignore WlShm);
        delegate_noop!($state: ignore WlShmPool);
        delegate_noop!($state: ignore WlSurface);
    };
}

ignore_buffer_and_surface_events!(ClientEvents);
ignore_buffer_and_surface_events!(WindowDispatch);
delegate_noop!(ClientEvents: ignore WlSubcompositor);
delegate_noop!(ClientEvents: ignore WlSubsurface);
