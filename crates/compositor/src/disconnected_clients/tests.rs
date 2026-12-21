use std::os::unix::net::UnixStream;
use std::sync::Arc;

use smithay::reexports::wayland_server::Display;
use smithay::reexports::wayland_server::backend::{ClientData, ClientId};

use super::DisconnectedClients;

struct NoData;

impl ClientData for NoData {}

fn connect_clients(count: usize) -> (Display<()>, Vec<ClientId>) {
    let display = Display::<()>::new().expect("display");
    let identifiers = (0..count)
        .map(|_| {
            let (server_end, _client_end) = UnixStream::pair().expect("socket pair");
            display
                .handle()
                .insert_client(server_end, Arc::new(NoData))
                .expect("client")
                .id()
        })
        .collect();
    (display, identifiers)
}

#[test]
fn reported_clients_are_drained_once() {
    let (_display, identifiers) = connect_clients(2);
    let clients = DisconnectedClients::default();
    let reporter = clients.reporter();
    identifiers
        .iter()
        .for_each(|identifier| reporter.send(identifier.clone()).expect("send"));
    assert_eq!(
        (clients.drain(), clients.drain().len()),
        (identifiers, 0),
        "reports come back once and in order, and a second drain is empty"
    );
}
