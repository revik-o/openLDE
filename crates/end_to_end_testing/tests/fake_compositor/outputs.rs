use wayland_server::protocol::wl_output::{Request, WlOutput};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, Resource};

use super::ServerState;
use super::announce::Announce;

#[derive(Clone)]
pub struct Outputs;

impl Announce<WlOutput> for Outputs {}

pub fn send_update(output: &WlOutput) {
    if output.version() >= 2 {
        output.scale(2);
        output.done();
    }
}

impl Dispatch<WlOutput, Outputs> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        output: &WlOutput,
        request: Request,
        _data: &Outputs,
        _handle: &DisplayHandle,
        _data_initializer: &mut DataInit<'_, Self>,
    ) {
        if matches!(request, Request::Release) {
            send_update(output);
        }
    }
}
