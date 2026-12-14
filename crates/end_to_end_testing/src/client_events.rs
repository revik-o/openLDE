use wayland_client::delegate_noop;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::wp::presentation_time::client::wp_presentation::WpPresentation;
use wayland_protocols::wp::single_pixel_buffer::v1::client::wp_single_pixel_buffer_manager_v1::WpSinglePixelBufferManagerV1;
use wayland_protocols::wp::viewporter::client::wp_viewporter::WpViewporter;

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
delegate_noop!(ClientEvents: ignore WpViewporter);
delegate_noop!(ClientEvents: ignore WpSinglePixelBufferManagerV1);
delegate_noop!(WindowDispatch: ignore WpViewporter);
