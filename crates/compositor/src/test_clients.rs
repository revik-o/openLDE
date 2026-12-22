use std::os::unix::net::UnixStream;
use std::sync::Arc;

use smithay::reexports::wayland_server::Display;
use smithay::reexports::wayland_server::backend::{ClientData, ClientId};

struct NoData;

impl ClientData for NoData {}

pub(crate) fn connect_client(display: &Display<()>) -> ClientId {
    let (server_end, _client_end) = UnixStream::pair().expect("socket pair");
    display
        .handle()
        .insert_client(server_end, Arc::new(NoData))
        .expect("client")
        .id()
}
