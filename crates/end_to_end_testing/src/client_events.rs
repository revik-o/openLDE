use wayland_client::delegate_noop;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::WlSurface;

pub(crate) struct ClientEvents;

delegate_noop!(ClientEvents: ignore WlBuffer);
delegate_noop!(ClientEvents: ignore WlCompositor);
delegate_noop!(ClientEvents: ignore WlShm);
delegate_noop!(ClientEvents: ignore WlShmPool);
delegate_noop!(ClientEvents: ignore WlSubcompositor);
delegate_noop!(ClientEvents: ignore WlSubsurface);
delegate_noop!(ClientEvents: ignore WlSurface);
