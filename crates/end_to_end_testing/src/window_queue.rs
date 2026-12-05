use std::error::Error;
use std::io::{Error as InputOutputError, ErrorKind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use bon::Builder;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use wayland_client::backend::WaylandError;
use wayland_client::{Connection, EventQueue};

use crate::registry_watch::RegistryWatch;
use crate::test_client_error::TestClientError;
use crate::test_window::TestWindow;
use crate::window_dispatch::WindowDispatch;
use crate::window_request::WindowRequest;

#[derive(Debug, Builder)]
pub(crate) struct WindowQueue {
    connection: Connection,
    queue: EventQueue<WindowDispatch>,
    state: WindowDispatch,
}

impl WindowQueue {
    pub(crate) fn initialize(
        registry_watch: &RegistryWatch,
        connection: &Connection,
        deadline: Instant,
    ) -> Result<Self, TestClientError> {
        let queue = connection.new_event_queue();
        let mut result = Self::builder()
            .connection(connection.clone())
            .queue(queue)
            .state(WindowDispatch::builder().build())
            .build();
        result.synchronize(deadline)?;
        result
            .state
            .bind_globals(registry_watch, &result.queue.handle());
        result.state.surface_globals()?;
        result.state.shared_memory()?;
        Ok(result)
    }

    pub(crate) fn open_window(
        &mut self,
        request: &WindowRequest,
        deadline: Instant,
    ) -> Result<TestWindow, TestClientError> {
        let window = TestWindow::create(&self.state, &self.queue.handle(), request)?;
        self.wait_until(deadline, || window.is_mapped())?;
        self.synchronize(deadline)?;
        Ok(window)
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

    fn synchronize(&mut self, deadline: Instant) -> Result<(), TestClientError> {
        let finished = Arc::new(AtomicBool::new(false));
        self.connection
            .display()
            .sync(&self.queue.handle(), Arc::clone(&finished));
        self.wait_until(deadline, || finished.load(Ordering::Relaxed))
    }

    fn wait_until(
        &mut self,
        deadline: Instant,
        condition: impl Fn() -> bool,
    ) -> Result<(), TestClientError> {
        loop {
            self.dispatch_pending()?;
            if condition() {
                return Ok(());
            }
            self.wait_for_socket(deadline)?;
        }
    }

    fn dispatch_queued(&mut self) -> Result<(), TestClientError> {
        self.queue
            .dispatch_pending(&mut self.state)
            .map_err(protocol_error)?;
        self.state.take_error()
    }

    fn wait_for_socket(&self, deadline: Instant) -> Result<(), TestClientError> {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(Self::timeout)?;
        let remaining = Timespec::try_from(remaining).map_err(protocol_error)?;
        let mut descriptors = [PollFd::new(&self.connection, self.flush()?)];
        match poll(&mut descriptors, Some(&remaining)) {
            Ok(0) => Err(Self::timeout()),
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

    fn timeout() -> TestClientError {
        TestClientError::InputOutput(InputOutputError::new(
            ErrorKind::TimedOut,
            "timed out opening an xdg toplevel",
        ))
    }
}

fn protocol_error(error: impl Error + Send + Sync + 'static) -> TestClientError {
    TestClientError::InputOutput(InputOutputError::other(error))
}
