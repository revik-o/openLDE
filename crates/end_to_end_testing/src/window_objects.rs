use bon::Builder;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::{
    Mode, ZxdgToplevelDecorationV1,
};
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::decoration_mode::DecorationMode;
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

    pub(crate) fn set_decoration_mode(&self, mode: DecorationMode) {
        let wire_mode = match mode {
            DecorationMode::ServerSide => Mode::ServerSide,
            DecorationMode::ClientSide => Mode::ClientSide,
        };
        self.decoration
            .iter()
            .for_each(|decoration| decoration.set_mode(wire_mode));
    }

    pub(crate) fn commit_geometry(&self, (width, height): (i32, i32)) {
        self.shell_surface.set_window_geometry(0, 0, width, height);
        self.surface.commit();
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
