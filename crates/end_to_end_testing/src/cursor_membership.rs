use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use wayland_client::backend::ObjectId;
use wayland_client::protocol::wl_output::{Event as OutputEvent, WlOutput};
use wayland_client::protocol::wl_surface::{Event as SurfaceEvent, WlSurface};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};

use crate::registry_watch::RegistryWatch;
use crate::window_dispatch::WindowDispatch;

const NAMED_OUTPUT_VERSION: u32 = 4;

#[derive(Clone, Debug, Default)]
pub(crate) struct CursorMembership {
    entered: Arc<Mutex<Vec<ObjectId>>>,
}

impl CursorMembership {
    pub(crate) fn names(&self, outputs: &OutputNames) -> Vec<String> {
        self.lock()
            .iter()
            .filter_map(|output| outputs.name_of(output))
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<ObjectId>> {
        self.entered.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Default)]
pub(crate) struct OutputNames {
    named: Vec<(WlOutput, String)>,
}

impl OutputNames {
    pub(crate) fn output_named(&self, name: &str) -> Option<&WlOutput> {
        self.named
            .iter()
            .find(|(_, candidate)| candidate == name)
            .map(|(output, _)| output)
    }

    fn name_of(&self, output: &ObjectId) -> Option<String> {
        self.named
            .iter()
            .find(|(candidate, _)| candidate.id() == *output)
            .map(|(_, name)| name.clone())
    }
}

pub(crate) fn bind_outputs(registry_watch: &RegistryWatch, handle: &QueueHandle<WindowDispatch>) {
    registry_watch
        .globals()
        .iter()
        .filter(|global| global.interface == WlOutput::interface().name)
        .for_each(|global| {
            let version = global.version.min(NAMED_OUTPUT_VERSION);
            let _: WlOutput = registry_watch
                .registry()
                .bind(global.name, version, handle, ());
        });
}

impl Dispatch<WlOutput, ()> for WindowDispatch {
    fn event(
        state: &mut Self,
        output: &WlOutput,
        event: OutputEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let OutputEvent::Name { name } = event {
            let names = &mut state.output_names_mutable().named;
            names.push((output.clone(), name));
        }
    }
}

impl Dispatch<WlSurface, CursorMembership> for WindowDispatch {
    fn event(
        _state: &mut Self,
        _surface: &WlSurface,
        event: SurfaceEvent,
        membership: &CursorMembership,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        match event {
            SurfaceEvent::Enter { output } => membership.lock().push(output.id()),
            SurfaceEvent::Leave { output } => {
                membership.lock().retain(|entered| *entered != output.id());
            }
            _ => {}
        }
    }
}
