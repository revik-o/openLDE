use std::sync::mpsc::{Receiver, Sender, channel};

use smithay::reexports::wayland_server::backend::ClientId;

pub(crate) struct DisconnectedClients {
    reporter: Sender<ClientId>,
    reports: Receiver<ClientId>,
}

impl Default for DisconnectedClients {
    fn default() -> Self {
        let (reporter, reports) = channel();
        Self { reporter, reports }
    }
}

impl DisconnectedClients {
    pub(crate) fn reporter(&self) -> Sender<ClientId> {
        self.reporter.clone()
    }

    pub(crate) fn drain(&self) -> Vec<ClientId> {
        self.reports.try_iter().collect()
    }
}

#[cfg(test)]
mod tests;
