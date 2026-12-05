use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use bon::Builder;
use wayland_client::Connection;
use wayland_client::globals::registry_queue_init;

use crate::OutputDescription;
use crate::client_events::ClientEvents;
use crate::output_events::OutputEvents;
use crate::registry_watch::RegistryWatch;
use crate::surface_session::SurfaceSession;
use crate::test_client_error::TestClientError;
use crate::test_window::TestWindow;
use crate::window_queue::WindowQueue;
use crate::window_request::WindowRequest;

const OPEN_WINDOW_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct TestClient {
    connection: Connection,
    output_registry: Mutex<Option<RegistryWatch>>,
    window_queue: Option<WindowQueue>,
}

impl TestClient {
    pub fn connect(socket_path: &Path) -> Result<Self, TestClientError> {
        let stream = UnixStream::connect(socket_path).map_err(TestClientError::InputOutput)?;
        let connection = Connection::from_socket(stream).map_err(TestClientError::Connection)?;
        Ok(Self::builder()
            .connection(connection)
            .output_registry(Mutex::new(None))
            .build())
    }

    pub fn outputs(&self) -> Result<Vec<OutputDescription>, TestClientError> {
        let mut slot = self
            .output_registry
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let watch = match &mut *slot {
            Some(watch) => watch,
            empty => empty.insert(RegistryWatch::new(&self.connection)?),
        };
        let descriptions = OutputEvents::collect(&self.connection, watch.globals());
        watch.drain().map_err(TestClientError::Dispatch)?;
        descriptions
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
