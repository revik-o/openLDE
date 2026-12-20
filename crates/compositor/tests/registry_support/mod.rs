use std::collections::HashMap;

use wayland_client::protocol::wl_registry::{Event as RegistryEvent, WlRegistry};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};

#[derive(Default)]
struct RegistryEvents {
    names: HashMap<String, Vec<u32>>,
}

pub struct GlobalNames {
    registry: WlRegistry,
    names: HashMap<String, Vec<u32>>,
}

impl GlobalNames {
    pub fn collect(connection: &Connection) -> Option<Self> {
        let mut queue = connection.new_event_queue::<RegistryEvents>();
        let registry = connection.display().get_registry(&queue.handle(), ());
        let mut events = RegistryEvents::default();
        queue.roundtrip(&mut events).ok()?;
        Some(Self {
            registry,
            names: events.names,
        })
    }

    pub fn bind<Interface, State>(
        &self,
        handle: &QueueHandle<State>,
        version: u32,
    ) -> Option<Interface>
    where
        Interface: Proxy + 'static,
        State: Dispatch<Interface, ()> + 'static,
    {
        let announced = self.names.get(Interface::interface().name)?;
        self.bind_nth(handle, (version, announced.len().checked_sub(1)?))
    }

    pub fn bind_nth<Interface, State>(
        &self,
        handle: &QueueHandle<State>,
        (version, index): (u32, usize),
    ) -> Option<Interface>
    where
        Interface: Proxy + 'static,
        State: Dispatch<Interface, ()> + 'static,
    {
        let name = self.names.get(Interface::interface().name)?.get(index)?;
        Some(self.registry.bind(*name, version, handle, ()))
    }
}

impl Dispatch<WlRegistry, ()> for RegistryEvents {
    fn event(
        events: &mut Self,
        _registry: &WlRegistry,
        event: RegistryEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let RegistryEvent::Global {
            name, interface, ..
        } = event
        {
            events.names.entry(interface).or_default().push(name);
        }
    }
}
