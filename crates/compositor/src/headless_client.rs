use std::sync::mpsc::Sender;

use smithay::reexports::wayland_server::backend::{ClientData, ClientId, DisconnectReason};
use smithay::wayland::compositor::CompositorClientState;

pub(crate) struct HeadlessClient {
    pub(crate) compositor: CompositorClientState,
    disconnected: Sender<ClientId>,
}

impl HeadlessClient {
    pub(crate) fn reporting_to(disconnected: Sender<ClientId>) -> Self {
        Self {
            compositor: CompositorClientState::default(),
            disconnected,
        }
    }
}

impl ClientData for HeadlessClient {
    fn disconnected(&self, client_id: ClientId, _reason: DisconnectReason) {
        let _ = self.disconnected.send(client_id);
    }
}
