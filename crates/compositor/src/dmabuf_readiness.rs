use smithay::reexports::calloop::Interest;
use smithay::reexports::wayland_server::DisplayHandle;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

use crate::commit_blockers::hold_commit;
use crate::compositor_state::HeadlessState;
use crate::drm_syncobj::{pending_acquire_point, pending_dmabuf};

pub(crate) fn wait_for_readable_buffer(
    state: &mut HeadlessState,
    _display: &DisplayHandle,
    surface: &WlSurface,
) {
    let Some(dmabuf) = pending_dmabuf(surface) else {
        return;
    };
    if pending_acquire_point(surface).is_some() {
        return;
    }
    if let Ok(blocker) = dmabuf.generate_blocker(Interest::READ) {
        hold_commit(state, surface, blocker);
    }
}
