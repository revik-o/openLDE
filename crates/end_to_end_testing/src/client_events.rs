use wayland_client::delegate_noop;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::wp::presentation_time::client::wp_presentation::WpPresentation;

use crate::window_dispatch::WindowDispatch;

pub(crate) struct ClientEvents;

macro_rules! ignore_shared_global_events {
    ($state:ty) => {
        delegate_noop!($state: ignore WlCompositor);
        delegate_noop!($state: ignore WlShm);
        delegate_noop!($state: ignore WlShmPool);
    };
}

ignore_shared_global_events!(ClientEvents);
ignore_shared_global_events!(WindowDispatch);
delegate_noop!(ClientEvents: ignore WlSubcompositor);
delegate_noop!(ClientEvents: ignore WlSubsurface);
delegate_noop!(WindowDispatch: ignore WlBuffer);
delegate_noop!(WindowDispatch: ignore WlSurface);
delegate_noop!(WindowDispatch: ignore WpPresentation);
