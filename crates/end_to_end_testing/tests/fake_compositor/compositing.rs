use wayland_server::protocol::wl_compositor::{Request, WlCompositor};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle};

use super::ServerState;
use super::announce::Announce;
use super::surface_data::SurfaceData;

#[derive(Clone)]
pub struct Compositing;

impl Announce<WlCompositor> for Compositing {}

impl Dispatch<WlCompositor, Compositing> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &WlCompositor,
        request: Request,
        _data: &Compositing,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let Request::CreateSurface { id } = request {
            data_initializer.init(id, SurfaceData::default());
        }
    }
}
