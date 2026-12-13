use wayland_client::backend::ObjectId;
use wayland_client::protocol::wl_surface::WlSurface;

use crate::ignored_events::kept_by;

pub(crate) type SurfaceAncestors = Vec<ObjectId>;

pub(crate) fn ancestors_of(surface: &WlSurface) -> impl Iterator<Item = ObjectId> {
    kept_by::<SurfaceAncestors>(surface)
        .into_iter()
        .flatten()
        .cloned()
}
