use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource};

use super::ServerState;

pub trait Announce<Interface> {
    fn announce(_resource: &Interface) {}
}

impl<Interface> Announce<Interface> for () {}

impl<Interface, Data> GlobalDispatch<Interface, Data> for ServerState
where
    Interface: Resource + 'static,
    Data: Announce<Interface> + Clone + Send + Sync + 'static,
    ServerState: Dispatch<Interface, Data>,
{
    fn bind(
        _state: &mut Self,
        _handle: &DisplayHandle,
        _client: &Client,
        resource: New<Interface>,
        data: &Data,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        let resource = data_initializer.init(resource, data.clone());
        Data::announce(&resource);
    }
}
