use smithay::reexports::wayland_server::Display;
use smithay::reexports::wayland_server::backend::ClientId;

use super::DisconnectedClients;
use crate::tests::test_clients::connect_client;

fn connect_clients(count: usize) -> (Display<()>, Vec<ClientId>) {
    let display = Display::<()>::new().expect("display");
    let identifiers = (0..count).map(|_| connect_client(&display)).collect();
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
