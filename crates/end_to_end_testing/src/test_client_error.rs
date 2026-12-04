use std::io::Error as InputOutputError;

use wayland_client::ConnectError;
use wayland_client::globals::GlobalError;

#[derive(Debug)]
pub enum TestClientError {
    InputOutput(InputOutputError),
    Connection(ConnectError),
    Registry(GlobalError),
    InvalidDimensions,
}
