use wayland_client::globals::{GlobalList, registry_queue_init};
use wayland_client::{Connection, DispatchError, EventQueue};

use crate::client_events::ClientEvents;
use crate::test_client_error::TestClientError;

#[derive(Debug)]
pub(crate) struct RegistryWatch {
    globals: GlobalList,
    queue: EventQueue<ClientEvents>,
}

impl RegistryWatch {
    pub(crate) fn new(connection: &Connection) -> Result<Self, TestClientError> {
        let (globals, queue) =
            registry_queue_init::<ClientEvents>(connection).map_err(TestClientError::Registry)?;
        Ok(Self { globals, queue })
    }

    pub(crate) fn globals(&self) -> &GlobalList {
        &self.globals
    }

    pub(crate) fn drain(&mut self) -> Result<(), DispatchError> {
        self.queue.dispatch_pending(&mut ClientEvents)?;
        Ok(())
    }
}

impl Drop for RegistryWatch {
    fn drop(&mut self) {
        let _drained = self.drain();
    }
}
