use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, Resource};

use super::ServerState;
use super::announce::Announce;

#[derive(Clone)]
pub struct Ignored;

impl<Interface> Announce<Interface> for Ignored {}

impl<Interface: Resource> Dispatch<Interface, Ignored> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &Interface,
        request: Interface::Request,
        _data: &Ignored,
        _handle: &DisplayHandle,
        _data_initializer: &mut DataInit<'_, Self>,
    ) {
        drop(request);
    }
}
