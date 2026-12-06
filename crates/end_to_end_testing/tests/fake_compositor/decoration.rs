use wayland_protocols::xdg::decoration::zv1::server::zxdg_decoration_manager_v1::{
    Request as ManagerRequest, ZxdgDecorationManagerV1,
};
use wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::{
    Mode, Request as DecorationRequest, ZxdgToplevelDecorationV1,
};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, WEnum};

use super::ServerState;
use super::announce::Announce;

#[derive(Clone)]
pub struct Decorations;

impl Announce<ZxdgDecorationManagerV1> for Decorations {}

impl Dispatch<ZxdgDecorationManagerV1, Decorations> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _manager: &ZxdgDecorationManagerV1,
        request: ManagerRequest,
        _data: &Decorations,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let ManagerRequest::GetToplevelDecoration { id, .. } = request {
            data_initializer
                .init(id, Decorations)
                .configure(Mode::ServerSide);
        }
    }
}

impl Dispatch<ZxdgToplevelDecorationV1, Decorations> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        decoration: &ZxdgToplevelDecorationV1,
        request: DecorationRequest,
        _data: &Decorations,
        _handle: &DisplayHandle,
        _data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let DecorationRequest::SetMode {
            mode: WEnum::Value(mode),
        } = request
        {
            decoration.configure(mode);
        }
    }
}
