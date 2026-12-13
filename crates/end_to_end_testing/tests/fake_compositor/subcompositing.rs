use wayland_server::protocol::wl_subcompositor::{Request, WlSubcompositor};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle};

use super::ServerState;
use super::announce::Announce;
use super::ignored::Ignored;

#[derive(Clone)]
pub struct Subcompositing;

impl Announce<WlSubcompositor> for Subcompositing {}

impl Dispatch<WlSubcompositor, Subcompositing> for ServerState {
    fn request(
        state: &mut Self,
        _client: &Client,
        _resource: &WlSubcompositor,
        request: Request,
        _data: &Subcompositing,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let Request::GetSubsurface { id, surface, .. } = request {
            data_initializer.init(id, Ignored);
            state.late_events.subsurfaces.push(surface);
        }
    }
}
