use std::any::Any;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use bon::Builder;
use wayland_client::Connection;

use crate::OutputDescription;
use crate::connection_wait::ClientConnection;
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
    connection: ClientConnection,
    registry_watch: Mutex<Option<RegistryWatch>>,
    window_queue: Option<WindowQueue>,
    session_queue_states: Mutex<Vec<Weak<dyn Any + Send + Sync>>>,
}

impl TestClient {
    pub fn connect(socket_path: &Path) -> Result<Self, TestClientError> {
        let stream = UnixStream::connect(socket_path).map_err(TestClientError::InputOutput)?;
        let connection = Connection::from_socket(stream).map_err(TestClientError::Connection)?;
        Ok(Self::builder()
            .connection(ClientConnection::new(connection))
            .registry_watch(Mutex::new(None))
            .session_queue_states(Mutex::default())
            .build())
    }

    pub fn outputs(&self) -> Result<Vec<OutputDescription>, TestClientError> {
        self.with_registry(OutputEvents::collect)
    }

    pub fn surface_session(&self) -> Result<SurfaceSession, TestClientError> {
        let session = self.with_registry(SurfaceSession::bind)?;
        with_lock(&self.session_queue_states, |states| {
            states.extend(session.queue_state());
        });
        Ok(session)
    }

    pub fn registry_states(&self) -> Vec<Weak<dyn Any + Send + Sync>> {
        let mut states: Vec<_> = with_lock(&self.registry_watch, |slot| {
            slot.iter().map(RegistryWatch::weak_state).collect()
        });
        with_lock(&self.session_queue_states, |queue_states| {
            states.extend_from_slice(queue_states);
        });
        states
    }

    pub fn global_interfaces(&self) -> Result<Vec<String>, TestClientError> {
        let globals = self.with_registry(|connection, watch| watch.refresh(connection))?;
        Ok(globals.into_iter().map(|global| global.interface).collect())
    }

    pub fn open_window(&mut self, request: &WindowRequest) -> Result<TestWindow, TestClientError> {
        request.validate()?;
        let deadline = Instant::now() + OPEN_WINDOW_TIMEOUT;
        let watch = self.with_registry(|_, watch| Ok(watch.clone()))?;
        let queue = match &mut self.window_queue {
            Some(queue) => queue,
            vacant => vacant.insert(WindowQueue::initialize(&watch, &self.connection, deadline)?),
        };
        queue.open_window(request, deadline)
    }

    pub fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        if let Some(queue) = &mut self.window_queue {
            queue.dispatch_pending()?;
        }
        Ok(())
    }

    fn with_registry<Answer>(
        &self,
        query: impl FnOnce(&ClientConnection, &RegistryWatch) -> Result<Answer, TestClientError>,
    ) -> Result<Answer, TestClientError> {
        with_lock(&self.registry_watch, |slot| {
            let watch = match slot {
                Some(watch) => watch,
                empty => empty.insert(RegistryWatch::new(&self.connection)?),
            };
            query(&self.connection, watch)
        })
    }
}

fn with_lock<Value, Answer>(
    mutex: &Mutex<Value>,
    access: impl FnOnce(&mut Value) -> Answer,
) -> Answer {
    let mut value = mutex.lock().unwrap_or_else(PoisonError::into_inner);
    access(&mut value)
}
