use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::reexports::calloop::Interest;
use smithay::reexports::wayland_server::DisplayHandle;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::{BufferAssignment, SurfaceAttributes, with_states};
use smithay::wayland::dmabuf::get_dmabuf;
use smithay::wayland::drm_syncobj::{DrmSyncPoint, DrmSyncobjCachedState};

use crate::commit_blockers::hold_commit;
use crate::compositor_state::HeadlessState;

pub(crate) fn wait_for_pending_buffer(
    state: &mut HeadlessState,
    _display: &DisplayHandle,
    surface: &WlSurface,
) {
    let Some((dmabuf, acquire_point)) = pending_buffer(surface) else {
        return;
    };
    match acquire_point {
        Some(point) => {
            if let Ok(blocker) = point.generate_blocker() {
                hold_commit(state, surface, blocker);
            }
        }
        None => {
            if let Ok(blocker) = dmabuf.generate_blocker(Interest::READ) {
                hold_commit(state, surface, blocker);
            }
        }
    }
}

fn pending_buffer(surface: &WlSurface) -> Option<(Dmabuf, Option<DrmSyncPoint>)> {
    with_states(surface, |states| {
        let dmabuf = match &states
            .cached_state
            .get::<SurfaceAttributes>()
            .pending()
            .buffer
        {
            Some(BufferAssignment::NewBuffer(buffer)) => get_dmabuf(buffer).ok().cloned(),
            _ => None,
        }?;
        let acquire_point = states
            .cached_state
            .get::<DrmSyncobjCachedState>()
            .pending()
            .acquire_point
            .clone();
        Some((dmabuf, acquire_point))
    })
}
