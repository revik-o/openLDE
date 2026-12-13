use bon::Builder;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::shell::client::xdg_popup::XdgPopup;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;

#[derive(Builder, Debug)]
pub(crate) struct PopupObjects {
    surface: WlSurface,
    shell_surface: XdgSurface,
    popup: XdgPopup,
}

impl PopupObjects {
    pub(crate) fn surface(&self) -> &WlSurface {
        &self.surface
    }

    pub(crate) fn shell_surface(&self) -> &XdgSurface {
        &self.shell_surface
    }

    pub(crate) fn popup(&self) -> &XdgPopup {
        &self.popup
    }
}

impl Drop for PopupObjects {
    fn drop(&mut self) {
        self.popup.destroy();
        self.shell_surface.destroy();
        self.surface.destroy();
    }
}
