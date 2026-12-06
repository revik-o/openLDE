use std::any::Any;
use std::ops::RangeInclusive;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use wayland_client::globals::{BindError, Global, GlobalError};
use wayland_client::protocol::wl_display::Request as DisplayRequest;
use wayland_client::protocol::wl_registry::{Event, WlRegistry};
use wayland_client::{Dispatch, Proxy, QueueHandle};

use crate::connection_wait::{ClientConnection, synchronize};
use crate::test_client_error::TestClientError;

#[derive(Debug, Default)]
pub(crate) struct RegistryState {
    globals: Mutex<Vec<Global>>,
}

impl RegistryState {
    fn lock(&self) -> MutexGuard<'_, Vec<Global>> {
        self.globals.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn apply(&self, event: &Event) {
        match *event {
            Event::Global {
                name,
                ref interface,
                version,
            } => self.lock().push(Global {
                name,
                interface: interface.clone(),
                version,
            }),
            Event::GlobalRemove { name } => self.lock().retain(|global| global.name != name),
            _ => {}
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct RegistryWatch {
    registry: WlRegistry,
    state: Arc<RegistryState>,
}

impl RegistryWatch {
    pub(crate) fn new(connection: &ClientConnection) -> Result<Self, TestClientError> {
        let state = Arc::new(RegistryState::default());
        let registry = connection
            .transport()
            .display()
            .send_constructor(DisplayRequest::GetRegistry {}, state.clone())
            .map_err(|error| TestClientError::Registry(GlobalError::InvalidId(error)))?;
        Ok(Self { registry, state })
    }

    pub(crate) fn refresh(
        &self,
        connection: &ClientConnection,
    ) -> Result<Vec<Global>, TestClientError> {
        synchronize(connection, None).map_err(TestClientError::for_registry_refresh)?;
        Ok(self.globals())
    }

    pub(crate) fn registry(&self) -> &WlRegistry {
        &self.registry
    }

    pub(crate) fn globals(&self) -> Vec<Global> {
        self.state.lock().clone()
    }

    pub(crate) fn bind<Interface, State>(
        &self,
        handle: &QueueHandle<State>,
        versions: RangeInclusive<u32>,
    ) -> Result<Interface, BindError>
    where
        Interface: Proxy + 'static,
        State: Dispatch<Interface, ()> + 'static,
    {
        let global = self
            .globals()
            .into_iter()
            .find(|global| global.interface == Interface::interface().name)
            .ok_or(BindError::NotPresent)?;
        if global.version < *versions.start() {
            return Err(BindError::UnsupportedVersion);
        }
        let version = global.version.min(*versions.end());
        Ok(self.registry.bind(global.name, version, handle, ()))
    }

    pub(crate) fn weak_state(&self) -> Weak<dyn Any + Send + Sync> {
        Arc::<RegistryState>::downgrade(&self.state)
    }
}
