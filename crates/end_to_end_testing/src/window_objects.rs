use bon::Builder;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::queue_states::QueueStates;

#[derive(Builder, Clone, Debug)]
pub(crate) struct WindowObjects {
    surface: WlSurface,
    shell_surface: XdgSurface,
    toplevel: XdgToplevel,
}

impl WindowObjects {
    pub(crate) fn observe(&self, queue_states: &QueueStates) {
        queue_states.observe(&self.toplevel);
    }

    pub(crate) fn destroy(&self) {
        self.toplevel.destroy();
        self.shell_surface.destroy();
        self.surface.destroy();
    }

    pub(crate) fn surface(&self) -> &WlSurface {
        &self.surface
    }
}
