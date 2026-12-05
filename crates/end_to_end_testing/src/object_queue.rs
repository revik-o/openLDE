use std::time::{Duration, Instant};

use bon::Builder;
use wayland_client::{EventQueue, QueueHandle};

use crate::connection_wait::{
    ClientConnection, flush, send_synchronize_request, wait_until as wait_for_condition,
};
use crate::test_client_error::TestClientError;

const RELEASE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Builder)]
pub(crate) struct ObjectQueue<State> {
    connection: ClientConnection,
    queue: EventQueue<State>,
    state: State,
}

impl<State> ObjectQueue<State> {
    pub(crate) fn new(connection: &ClientConnection, state: State) -> Self {
        Self::builder()
            .connection(connection.clone())
            .queue(connection.transport().new_event_queue())
            .state(state)
            .build()
    }

    pub(crate) fn handle(&self) -> QueueHandle<State> {
        self.queue.handle()
    }

    pub(crate) fn state(&self) -> &State {
        &self.state
    }

    pub(crate) fn mutable_state(&mut self) -> &mut State {
        &mut self.state
    }

    pub(crate) fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        flush(&self.connection)?;
        self.connection.read_available_events()?;
        self.dispatch_queued()?;
        flush(&self.connection)?;
        Ok(())
    }

    pub(crate) fn synchronize(&mut self, deadline: Option<Instant>) -> Result<(), TestClientError> {
        let flag = send_synchronize_request(&self.connection)?;
        self.wait_until(deadline, |_| Ok(flag.is_done()))?;
        self.dispatch_queued()
    }

    pub(crate) fn roundtrip(&mut self) -> Result<(), TestClientError> {
        self.synchronize(None)
            .map_err(TestClientError::for_roundtrip_dispatch)
    }

    pub(crate) fn wait_until(
        &mut self,
        deadline: Option<Instant>,
        mut condition: impl FnMut(&mut State) -> Result<bool, TestClientError>,
    ) -> Result<(), TestClientError> {
        let connection = self.connection.clone();
        wait_for_condition(&connection, deadline, || {
            self.dispatch_pending()?;
            condition(&mut self.state)
        })
    }

    fn dispatch_queued(&mut self) -> Result<(), TestClientError> {
        self.queue
            .dispatch_pending(&mut self.state)
            .map_err(TestClientError::Dispatch)?;
        Ok(())
    }
}

impl<State> Drop for ObjectQueue<State> {
    fn drop(&mut self) {
        let _ = self.synchronize(Some(Instant::now() + RELEASE_TIMEOUT));
        let _ = self.dispatch_queued();
    }
}
