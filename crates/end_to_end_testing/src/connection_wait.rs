use std::error::Error;
use std::io::{Error as InputOutputError, ErrorKind};
use std::slice::from_mut;
use std::sync::{Arc, Mutex, TryLockError};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use wayland_client::backend::{ReadEventsGuard, WaylandError};
use wayland_client::protocol::wl_callback::WlCallback;
use wayland_client::protocol::wl_display::Request as DisplayRequest;
use wayland_client::{Connection, DispatchError, Proxy};

use crate::synchronize_flag::SynchronizeFlag;
use crate::test_client_error::TestClientError;

const RECHECK_INTERVAL: Duration = Duration::from_millis(5);

#[derive(Clone, Debug)]
pub(crate) struct ClientConnection {
    transport: Connection,
    reader: Arc<Mutex<()>>,
}

impl ClientConnection {
    pub(crate) fn new(transport: Connection) -> Self {
        Self {
            transport,
            reader: Arc::default(),
        }
    }

    pub(crate) fn transport(&self) -> &Connection {
        &self.transport
    }

    pub(crate) fn read_available_events(&self) -> Result<(), TestClientError> {
        let _reader = match self.reader.try_lock() {
            Ok(reader) => reader,
            Err(TryLockError::Poisoned(error)) => error.into_inner(),
            Err(TryLockError::WouldBlock) => return Ok(()),
        };
        if !socket_ready(&self.transport, PollFlags::IN, Duration::ZERO)? {
            return Ok(());
        }
        let events = self.transport.prepare_read().map_or_else(
            || self.transport.backend().dispatch_inner_queue(),
            ReadEventsGuard::read,
        );
        match events {
            Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => Ok(()),
            Err(error) => Err(backend_error(error)),
            Ok(_) => Ok(()),
        }
    }
}

pub(crate) fn synchronize(
    connection: &ClientConnection,
    deadline: Option<Instant>,
) -> Result<(), TestClientError> {
    let flag = send_synchronize_request(connection)?;
    wait_until(connection, deadline, || {
        connection.read_available_events()?;
        Ok(flag.is_done())
    })
}

pub(crate) fn send_synchronize_request(
    connection: &ClientConnection,
) -> Result<Arc<SynchronizeFlag>, TestClientError> {
    let flag = Arc::new(SynchronizeFlag::default());
    connection
        .transport()
        .display()
        .send_constructor::<WlCallback>(DisplayRequest::Sync {}, flag.clone())
        .map_err(protocol_error)?;
    Ok(flag)
}

pub(crate) fn wait_until(
    connection: &ClientConnection,
    deadline: Option<Instant>,
    mut condition: impl FnMut() -> Result<bool, TestClientError>,
) -> Result<(), TestClientError> {
    while !condition()? {
        wait_for_socket(connection, deadline)?;
    }
    Ok(())
}

pub(crate) fn flush(connection: &ClientConnection) -> Result<PollFlags, TestClientError> {
    match connection.transport().flush() {
        Ok(()) => Ok(PollFlags::IN),
        Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {
            Ok(PollFlags::IN | PollFlags::OUT)
        }
        Err(error) => Err(backend_error(error)),
    }
}

fn protocol_error(error: impl Error + Send + Sync + 'static) -> TestClientError {
    TestClientError::InputOutput(InputOutputError::other(error))
}

fn wait_for_socket(
    connection: &ClientConnection,
    deadline: Option<Instant>,
) -> Result<(), TestClientError> {
    let interest = flush(connection)?;
    socket_ready(connection.transport(), interest, next_wait(deadline)?)?;
    Ok(())
}

fn socket_ready(
    transport: &Connection,
    interest: PollFlags,
    duration: Duration,
) -> Result<bool, TestClientError> {
    let wait = Timespec::try_from(duration).map_err(protocol_error)?;
    let mut descriptor = PollFd::new(transport, interest);
    match poll(from_mut(&mut descriptor), Some(&wait)) {
        Ok(_) => Ok(!descriptor.revents().is_empty()),
        Err(Errno::INTR) => Ok(false),
        Err(error) => Err(protocol_error(error)),
    }
}

fn next_wait(deadline: Option<Instant>) -> Result<Duration, TestClientError> {
    deadline.map_or(Ok(RECHECK_INTERVAL), |deadline| {
        deadline
            .checked_duration_since(Instant::now())
            .map(|remaining| remaining.min(RECHECK_INTERVAL))
            .ok_or_else(timeout)
    })
}

fn timeout() -> TestClientError {
    TestClientError::InputOutput(InputOutputError::new(
        ErrorKind::TimedOut,
        "timed out waiting for the Wayland compositor",
    ))
}

fn backend_error(error: WaylandError) -> TestClientError {
    TestClientError::Dispatch(DispatchError::Backend(error))
}
