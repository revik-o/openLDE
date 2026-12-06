use smithay::reexports::wayland_server::backend::{ClientId, DisconnectReason};

use crate::compositor_state::HeadlessState;

impl HeadlessState {
    pub(crate) fn disconnect_clients(&mut self) -> Vec<ClientId> {
        self.release_popup_grab();
        self.clear_selections();
        let backend = self.display.backend_handle();
        let mut clients = Vec::new();
        backend.with_all_clients(|client| clients.push(client));
        clients
            .iter()
            .cloned()
            .for_each(|client| backend.kill_client(client, DisconnectReason::ConnectionClosed));
        clients
    }
}
