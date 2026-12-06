use std::fmt::Debug;

use wayland_client::QueueHandle;
use wayland_client::protocol::wl_seat::WlSeat;

use crate::offered::Offered;
use crate::registry_watch::RegistryWatch;
use crate::selection_slot::SelectionSlot;
use crate::source_payload::SourcePayload;
use crate::window_dispatch::WindowDispatch;

pub(crate) trait SelectionProtocol: Sized + Debug + Send + Sync + 'static {
    type Offer: Offered;

    fn bind(
        registry_watch: &RegistryWatch,
        seat: &WlSeat,
        handle: &QueueHandle<WindowDispatch>,
    ) -> Option<Self>;

    fn slot(&self) -> &SelectionSlot<Self::Offer>;

    fn publish(&self, payload: SourcePayload, handle: &QueueHandle<WindowDispatch>);
}
