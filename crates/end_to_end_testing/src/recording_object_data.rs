use std::os::fd::OwnedFd;
use std::sync::Arc;

use wayland_client::backend::protocol::Message;
use wayland_client::backend::{Backend, ObjectData, ObjectId};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::{Connection, Proxy};
use wayland_protocols::wp::presentation_time::client::wp_presentation_feedback::WpPresentationFeedback;

use crate::presentation_log::PresentationLog;
use crate::registry_watch::RegistryState;

macro_rules! record_events {
    ($state:ty, $interface:ty) => {
        impl ObjectData for $state {
            fn event(
                self: Arc<Self>,
                backend: &Backend,
                message: Message<ObjectId, OwnedFd>,
            ) -> Option<Arc<dyn ObjectData>> {
                let connection = Connection::from_backend(backend.clone());
                if let Ok((_object, event)) = <$interface>::parse_event(&connection, message) {
                    self.apply(&event);
                }
                None
            }

            fn destroyed(&self, _object_id: ObjectId) {}
        }
    };
}

record_events!(RegistryState, WlRegistry);
record_events!(PresentationLog, WpPresentationFeedback);
