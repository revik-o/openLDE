use wayland_protocols::xdg::shell::server::xdg_surface::{
    Request as ShellSurfaceRequest, XdgSurface,
};
use wayland_protocols::xdg::shell::server::xdg_wm_base::{Request as ShellRequest, XdgWmBase};
use wayland_server::protocol::wl_surface::WlSurface;
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, Resource};

use super::ServerState;
use super::announce::Announce;
use super::ignored::Ignored;
use super::surface_data::SurfaceData;

#[derive(Clone)]
pub struct Shell;

impl Announce<XdgWmBase> for Shell {}

impl Dispatch<XdgWmBase, Shell> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &XdgWmBase,
        request: ShellRequest,
        _data: &Shell,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let ShellRequest::GetXdgSurface { id, surface } = request {
            data_initializer.init(id, surface);
        }
    }
}

impl Dispatch<XdgSurface, WlSurface> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        shell_surface: &XdgSurface,
        request: ShellSurfaceRequest,
        surface: &WlSurface,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let ShellSurfaceRequest::GetToplevel { id } = request {
            let toplevel = data_initializer.init(id, Ignored);
            if let Some(data) = surface.data::<SurfaceData>() {
                data.assign_toplevel(shell_surface, toplevel);
            }
        }
    }
}
