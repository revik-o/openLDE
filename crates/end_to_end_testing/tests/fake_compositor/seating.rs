use wayland_server::protocol::wl_seat::{Capability, Request, WlSeat};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle};

use super::ServerState;
use super::announce::Announce;
use super::ignored::Ignored;

#[derive(Clone)]
pub struct Seating;

impl Announce<WlSeat> for Seating {
    fn announce(seat: &WlSeat) {
        seat.capabilities(Capability::Pointer);
    }
}

impl Dispatch<WlSeat, Seating> for ServerState {
    fn request(
        state: &mut Self,
        _client: &Client,
        _resource: &WlSeat,
        request: Request,
        _data: &Seating,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let Request::GetPointer { id } = request {
            let pointer = data_initializer.init(id, Ignored);
            state.late_events.pointers.push(pointer);
        }
    }
}
