use std::sync::Arc;

use wayland_client::QueueHandle;
use wayland_client::protocol::wl_seat::WlSeat;

use crate::clipboard_protocol::ClipboardProtocol;
use crate::primary_protocol::PrimaryProtocol;
use crate::registry_watch::RegistryWatch;
use crate::selection_endpoint::SelectionEndpoint;
use crate::window_dispatch::WindowDispatch;

#[derive(Clone, Debug, Default)]
pub(crate) struct Selections {
    clipboard: Option<Arc<SelectionEndpoint<ClipboardProtocol>>>,
    primary: Option<Arc<SelectionEndpoint<PrimaryProtocol>>>,
}

impl Selections {
    pub(crate) fn bind(
        registry_watch: &RegistryWatch,
        seat: &WlSeat,
        queue: &QueueHandle<WindowDispatch>,
    ) -> Self {
        Self {
            clipboard: SelectionEndpoint::bind(registry_watch, seat, queue).map(Arc::new),
            primary: SelectionEndpoint::bind(registry_watch, seat, queue).map(Arc::new),
        }
    }

    pub(crate) fn clipboard(&self) -> Option<&SelectionEndpoint<ClipboardProtocol>> {
        self.clipboard.as_deref()
    }

    pub(crate) fn primary(&self) -> Option<&SelectionEndpoint<PrimaryProtocol>> {
        self.primary.as_deref()
    }
}
