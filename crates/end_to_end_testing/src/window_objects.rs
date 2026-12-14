use bon::Builder;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::queue_states::QueueStates;
use crate::surface_viewport::SurfaceViewport;

#[derive(Builder, Clone, Debug)]
pub(crate) struct WindowObjects {
    surface: WlSurface,
    viewport: SurfaceViewport,
    shell_surface: XdgSurface,
    toplevel: XdgToplevel,
    decoration: Option<ZxdgToplevelDecorationV1>,
}

impl WindowObjects {
    pub(crate) fn observe(&self, queue_states: &QueueStates) {
        queue_states.observe(&self.toplevel);
    }

    pub(crate) fn destroy(&self) {
        if let Some(decoration) = &self.decoration {
            decoration.destroy();
        }
        self.toplevel.destroy();
        self.shell_surface.destroy();
        self.viewport.destroy();
        self.surface.destroy();
    }

    pub(crate) fn shell_surface(&self) -> &XdgSurface {
        &self.shell_surface
    }

    pub(crate) fn surface(&self) -> &WlSurface {
        &self.surface
    }

    pub(crate) fn viewport(&self) -> &SurfaceViewport {
        &self.viewport
    }

    pub(crate) fn toplevel(&self) -> &XdgToplevel {
        &self.toplevel
    }
}
