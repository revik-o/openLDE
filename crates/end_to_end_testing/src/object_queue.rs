use std::error::Error;
use std::io::{Error as InputOutputError, ErrorKind};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bon::Builder;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use wayland_client::backend::WaylandError;
use wayland_client::protocol::wl_callback::WlCallback;
use wayland_client::protocol::wl_display::Request as DisplayRequest;
use wayland_client::{Connection, EventQueue, Proxy, QueueHandle};

use crate::synchronize_flag::SynchronizeFlag;
use crate::test_client_error::TestClientError;

const RELEASE_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Builder)]
pub(crate) struct ObjectQueue<State> {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
}

impl<State> ObjectQueue<State> {
    pub(crate) fn new(connection: &Connection, state: State) -> Self {
        Self::builder()
            .connection(connection.clone())
            .queue(connection.new_event_queue())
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

    pub(crate) fn roundtrip(&mut self) -> Result<(), TestClientError> {
        self.queue
            .roundtrip(&mut self.state)
            .map_err(TestClientError::Dispatch)?;
        Ok(())
    }

    pub(crate) fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        self.flush()?;
        if let Some(guard) = self.queue.prepare_read() {
            match guard.read() {
                Ok(_) => {}
                Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
                Err(error) => return Err(protocol_error(error)),
            }
        }
        self.dispatch_queued()?;
        self.flush()?;
        Ok(())
    }

    pub(crate) fn synchronize(&mut self, deadline: Instant) -> Result<(), TestClientError> {
        let flag = Arc::new(SynchronizeFlag::default());
        self.connection
            .display()
            .send_constructor::<WlCallback>(DisplayRequest::Sync {}, flag.clone())
            .map_err(protocol_error)?;
        self.wait_until(deadline, |_| Ok(flag.is_done()))
    }

    pub(crate) fn wait_until(
        &mut self,
        deadline: Instant,
        mut condition: impl FnMut(&mut State) -> Result<bool, TestClientError>,
    ) -> Result<(), TestClientError> {
        loop {
            self.dispatch_pending()?;
            if condition(&mut self.state)? {
                return Ok(());
            }
            self.wait_for_socket(deadline)?;
        }
    }

    fn dispatch_queued(&mut self) -> Result<(), TestClientError> {
        self.queue
            .dispatch_pending(&mut self.state)
            .map_err(protocol_error)?;
        Ok(())
    }

    fn wait_for_socket(&self, deadline: Instant) -> Result<(), TestClientError> {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(timeout)?;
        let remaining = Timespec::try_from(remaining).map_err(protocol_error)?;
        let mut descriptors = [PollFd::new(&self.connection, self.flush()?)];
        match poll(&mut descriptors, Some(&remaining)) {
            Ok(0) => Err(timeout()),
            Ok(_) | Err(Errno::INTR) => Ok(()),
            Err(error) => Err(protocol_error(error)),
        }
    }

    fn flush(&self) -> Result<PollFlags, TestClientError> {
        match self.queue.flush() {
            Ok(()) => Ok(PollFlags::IN),
            Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
                Ok(PollFlags::IN | PollFlags::OUT)
            }
            Err(error) => Err(protocol_error(error)),
        }
    }
}

impl<State> Drop for ObjectQueue<State> {
    fn drop(&mut self) {
        let _ = self.synchronize(Instant::now() + RELEASE_TIMEOUT);
        let _ = self.dispatch_queued();
    }
}

fn timeout() -> TestClientError {
    TestClientError::InputOutput(InputOutputError::new(
        ErrorKind::TimedOut,
        "timed out waiting for the Wayland compositor",
    ))
}

fn protocol_error(error: impl Error + Send + Sync + 'static) -> TestClientError {
    TestClientError::InputOutput(InputOutputError::other(error))
}
