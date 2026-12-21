use std::mem::take;

use wayland_client::protocol::wl_output::{Event as OutputEvent, Mode, WlOutput};
use wayland_client::{Connection, Dispatch, DispatchError, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::xdg::xdg_output::zv1::client::zxdg_output_manager_v1::ZxdgOutputManagerV1;
use wayland_protocols::xdg::xdg_output::zv1::client::zxdg_output_v1::{
    Event as LogicalEvent, ZxdgOutputV1,
};

use crate::OutputDescription;
use crate::connection_wait::ClientConnection;
use crate::object_queue::ObjectQueue;
use crate::queue_states::QueueStates;
use crate::registry_watch::RegistryWatch;
use crate::test_client_error::TestClientError;

type BoundOutputs = Vec<(WlOutput, ZxdgOutputV1)>;

#[derive(Default)]
pub(crate) struct OutputEvents {
    descriptions: Vec<OutputDescription>,
}

impl OutputEvents {
    pub(crate) fn collect(
        connection: &ClientConnection,
        registry_watch: &RegistryWatch,
        queue_states: &QueueStates,
    ) -> Result<Vec<OutputDescription>, TestClientError> {
        let mut queue = ObjectQueue::new(connection, Self::default());
        queue.roundtrip()?;
        let handle = queue.handle();
        let (manager, outputs) = queue.mutable_state().bind(registry_watch, &handle)?;
        observe(queue_states, &outputs);
        queue.roundtrip()?;
        release(&manager, &outputs);
        connection
            .transport()
            .flush()
            .map_err(|error| TestClientError::Dispatch(DispatchError::Backend(error)))?;
        Ok(take(&mut queue.mutable_state().descriptions))
    }

    fn bind(
        &mut self,
        registry_watch: &RegistryWatch,
        handle: &QueueHandle<Self>,
    ) -> Result<(ZxdgOutputManagerV1, BoundOutputs), TestClientError> {
        let manager: ZxdgOutputManagerV1 = registry_watch
            .bind(handle, 3..=3)
            .map_err(TestClientError::Binding)?;
        let outputs: BoundOutputs = registry_watch
            .globals()
            .iter()
            .filter(|global| global.interface == "wl_output")
            .enumerate()
            .map(|(index, global)| {
                let output: WlOutput =
                    registry_watch
                        .registry()
                        .bind(global.name, 4, handle, index);
                let logical = manager.get_xdg_output(&output, handle, index);
                (output, logical)
            })
            .collect();
        self.descriptions = registry_watch
            .globals()
            .iter()
            .filter(|global| global.interface == "wl_output")
            .map(|global| OutputDescription::builder().global(global.name).build())
            .collect();
        Ok((manager, outputs))
    }
}

fn observe(queue_states: &QueueStates, outputs: &[(WlOutput, ZxdgOutputV1)]) {
    outputs.iter().for_each(|(output, logical)| {
        queue_states.observe(output);
        queue_states.observe(logical);
    });
}

fn release(manager: &ZxdgOutputManagerV1, outputs: &[(WlOutput, ZxdgOutputV1)]) {
    outputs.iter().for_each(|(output, logical)| {
        logical.destroy();
        output.release();
    });
    manager.destroy();
}

impl Dispatch<WlOutput, usize> for OutputEvents {
    fn event(
        state: &mut Self,
        _proxy: &WlOutput,
        event: OutputEvent,
        index: &usize,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let Some(description) = state.descriptions.get_mut(*index) else {
            return;
        };
        match event {
            OutputEvent::Name { name } => description.name = name,
            OutputEvent::Scale { factor } => description.scale = factor,
            OutputEvent::Mode {
                flags: WEnum::Value(flags),
                width,
                height,
                refresh,
            } if flags.contains(Mode::Current) => description.mode = (width, height, refresh),
            _ => {}
        }
    }
}

impl Dispatch<ZxdgOutputV1, usize> for OutputEvents {
    fn event(
        state: &mut Self,
        _proxy: &ZxdgOutputV1,
        event: LogicalEvent,
        index: &usize,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let Some(description) = state.descriptions.get_mut(*index) else {
            return;
        };
        match event {
            LogicalEvent::LogicalPosition { x, y } => description.logical_position = (x, y),
            LogicalEvent::LogicalSize { width, height } => {
                description.logical_size = (width, height);
            }
            _ => {}
        }
    }
}

delegate_noop!(OutputEvents: ignore ZxdgOutputManagerV1);
