use std::io::Error as InputOutputError;

use wayland_client::globals::{BindError, GlobalError};
use wayland_client::{ConnectError, DispatchError};

#[derive(Debug)]
pub enum TestClientError {
    InputOutput(InputOutputError),
    Connection(ConnectError),
    Registry(GlobalError),
    InvalidDimensions,
    Binding(BindError),
    Dispatch(DispatchError),
}
