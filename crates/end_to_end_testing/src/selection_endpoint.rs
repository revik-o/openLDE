use std::sync::{Mutex, PoisonError};

use bon::Builder;
use wayland_client::QueueHandle;
use wayland_client::protocol::wl_seat::WlSeat;

use crate::reception::Reception;
use crate::registry_watch::RegistryWatch;
use crate::selection_protocol::SelectionProtocol;
use crate::source_payload::SourcePayload;
use crate::window_dispatch::WindowDispatch;

#[derive(Builder, Debug)]
pub(crate) struct SelectionEndpoint<Protocol: SelectionProtocol> {
    protocol: Protocol,
    queue: QueueHandle<WindowDispatch>,
    #[builder(default)]
    reception: Mutex<Option<Reception>>,
}

impl<Protocol: SelectionProtocol> SelectionEndpoint<Protocol> {
    pub(crate) fn bind(
        registry_watch: &RegistryWatch,
        seat: &WlSeat,
        queue: &QueueHandle<WindowDispatch>,
    ) -> Option<Self> {
        let protocol = Protocol::bind(registry_watch, seat, queue)?;
        Some(
            Self::builder()
                .protocol(protocol)
                .queue(queue.clone())
                .build(),
        )
    }

    pub(crate) fn set(&self, mime_type: &str, bytes: &[u8]) {
        let payload = SourcePayload::builder()
            .mime_type(mime_type.to_owned())
            .bytes(bytes.to_vec())
            .build();
        self.protocol.publish(payload, &self.queue);
    }

    pub(crate) fn offered(&self) -> Vec<String> {
        self.protocol.slot().mime_types()
    }

    pub(crate) fn receive(&self, mime_type: &str) -> Option<Vec<u8>> {
        let mut reception = self
            .reception
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if reception.is_none() {
            *reception = Reception::start(&self.protocol.slot().current()?, mime_type);
        }
        let finished = reception.as_mut()?.collect();
        if finished.is_some() {
            *reception = None;
        }
        finished
    }
}
