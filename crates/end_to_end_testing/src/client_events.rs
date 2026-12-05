use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_registry::{Event, WlRegistry};
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::protocol::wl_subsurface::WlSubsurface;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};

pub(crate) struct ClientEvents;

impl Dispatch<WlRegistry, GlobalListContents> for ClientEvents {
    fn event(
        _state: &mut Self,
        _proxy: &WlRegistry,
        _event: Event,
        _data: &GlobalListContents,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(ClientEvents: ignore WlBuffer);
delegate_noop!(ClientEvents: ignore WlCompositor);
delegate_noop!(ClientEvents: ignore WlShm);
delegate_noop!(ClientEvents: ignore WlShmPool);
delegate_noop!(ClientEvents: ignore WlSubcompositor);
delegate_noop!(ClientEvents: ignore WlSubsurface);
delegate_noop!(ClientEvents: ignore WlSurface);
