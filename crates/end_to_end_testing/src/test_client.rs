use std::os::unix::net::UnixStream;
use std::path::Path;

use wayland_client::Connection;
use wayland_client::globals::registry_queue_init;

use crate::client_events::ClientEvents;
use crate::surface_session::SurfaceSession;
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

    pub fn surface_session(&self) -> Result<SurfaceSession, TestClientError> {
        SurfaceSession::bind(&self.connection)
    }

    pub fn global_interfaces(&self) -> Result<Vec<String>, TestClientError> {
        let (globals, _queue) = registry_queue_init::<ClientEvents>(&self.connection)
            .map_err(TestClientError::Registry)?;
        Ok(globals
            .contents()
            .clone_list()
            .into_iter()
            .map(|global| global.interface)
            .collect())
    }
}
