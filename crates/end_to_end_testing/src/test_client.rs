use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use wayland_client::Connection;
use wayland_client::globals::registry_queue_init;

use crate::client_events::ClientEvents;
use crate::surface_session::SurfaceSession;
use crate::test_client_error::TestClientError;
use crate::test_window::TestWindow;
use crate::window_queue::WindowQueue;
use crate::window_request::WindowRequest;

const OPEN_WINDOW_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug)]
pub struct TestClient {
    connection: Connection,
    window_queue: Option<WindowQueue>,
}

impl TestClient {
    pub fn connect(socket_path: &Path) -> Result<Self, TestClientError> {
        let stream = UnixStream::connect(socket_path).map_err(TestClientError::InputOutput)?;
        let connection = Connection::from_socket(stream).map_err(TestClientError::Connection)?;
        Ok(Self {
            connection,
            window_queue: None,
        })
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

    pub fn open_window(&mut self, request: &WindowRequest) -> Result<TestWindow, TestClientError> {
        request.validate()?;
        let deadline = Instant::now() + OPEN_WINDOW_TIMEOUT;
        let queue = match &mut self.window_queue {
            Some(queue) => queue,
            vacant => vacant.insert(WindowQueue::initialize(&self.connection, deadline)?),
        };
        queue.open_window(request, deadline)
    }

    pub fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        if let Some(queue) = &mut self.window_queue {
            queue.dispatch_pending()?;
        }
        Ok(())
    }
}
