use std::os::unix::net::UnixStream;
use std::path::Path;

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{Event, WlRegistry};
use wayland_client::{Connection, Dispatch, QueueHandle};

use crate::test_client_error::TestClientError;

#[derive(Debug)]
pub struct TestClient {
    connection: Connection,
}

impl TestClient {
    pub fn connect(socket_path: &Path) -> Result<Self, TestClientError> {
        let stream = UnixStream::connect(socket_path).map_err(TestClientError::InputOutput)?;
        let connection = Connection::from_socket(stream).map_err(TestClientError::Connection)?;
        Ok(Self { connection })
    }

    pub fn global_interfaces(&self) -> Result<Vec<String>, TestClientError> {
        let (globals, _queue) =
            registry_queue_init::<Self>(&self.connection).map_err(TestClientError::Registry)?;
        Ok(globals
            .contents()
            .clone_list()
            .into_iter()
            .map(|global| global.interface)
            .collect())
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for TestClient {
    fn event(
        _state: &mut Self,
        _proxy: &WlRegistry,
        _event: Event,
        _data: &GlobalListContents,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
    }
}
