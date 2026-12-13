use std::os::fd::OwnedFd;
use std::sync::Arc;

use wayland_client::Proxy;
use wayland_client::backend::protocol::Message;
use wayland_client::backend::{Backend, ObjectData, ObjectId};

struct IgnoredEvents<Kept> {
    kept: Kept,
}

impl<Kept: Send + Sync + 'static> ObjectData for IgnoredEvents<Kept> {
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
    create_keeping(parent, request, ())
}

pub(crate) fn create_keeping<Parent: Proxy, Child: Proxy, Kept: Send + Sync + 'static>(
    parent: &Parent,
    request: Parent::Request<'static>,
    kept: Kept,
) -> Child {
    parent
        .send_constructor(request, Arc::new(IgnoredEvents { kept }))
        .unwrap_or_else(|_| Child::inert(parent.backend().clone()))
}

pub(crate) fn kept_by<Kept: Send + Sync + 'static>(proxy: &impl Proxy) -> Option<&Kept> {
    proxy
        .object_data()?
        .downcast_ref::<IgnoredEvents<Kept>>()
        .map(|data| &data.kept)
}
