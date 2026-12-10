use std::io::Error as InputOutputError;

use wayland_client::backend::WaylandError;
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

impl TestClientError {
    pub(crate) fn for_window_queue(self) -> Self {
        match self {
            Self::Dispatch(DispatchError::Backend(WaylandError::Io(error))) => {
                Self::InputOutput(error)
            }
            Self::Dispatch(DispatchError::Backend(error)) => {
                Self::InputOutput(InputOutputError::other(error))
            }
            Self::Dispatch(error) => Self::InputOutput(InputOutputError::other(error)),
            other => other,
        }
    }

    pub(crate) fn for_registry_refresh(self) -> Self {
        match self.for_roundtrip_dispatch() {
            Self::Dispatch(DispatchError::Backend(error)) => {
                Self::Registry(GlobalError::Backend(error))
            }
            other => other,
        }
    }

    pub(crate) fn for_roundtrip_dispatch(self) -> Self {
        match self {
            Self::InputOutput(error) => {
                Self::Dispatch(DispatchError::Backend(WaylandError::Io(error)))
            }
            other => other,
        }
    }
}
