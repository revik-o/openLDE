use std::os::fd::OwnedFd;
use std::sync::Arc;

use wayland_client::Proxy;
use wayland_client::backend::protocol::Message;
use wayland_client::backend::{Backend, ObjectData, ObjectId};

struct IgnoredEvents;

impl ObjectData for IgnoredEvents {
    fn event(
        self: Arc<Self>,
        _backend: &Backend,
        _message: Message<ObjectId, OwnedFd>,
    ) -> Option<Arc<dyn ObjectData>> {
        None
    }

    fn destroyed(&self, _object_id: ObjectId) {}
}

pub(crate) fn create_ignoring_events<Parent: Proxy, Child: Proxy>(
    parent: &Parent,
    request: Parent::Request<'static>,
) -> Child {
    parent
        .send_constructor(request, Arc::new(IgnoredEvents))
        .unwrap_or_else(|_| Child::inert(parent.backend().clone()))
}
