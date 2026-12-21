use smithay::backend::drm::DrmDeviceFd;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{DisplayHandle, Resource};
use smithay::wayland::compositor::{
    BufferAssignment, CompositorHandler, SurfaceAttributes, add_blocker, with_states,
};
use smithay::wayland::drm_syncobj::{
    DrmSyncPoint, DrmSyncobjCachedState, DrmSyncobjHandler, DrmSyncobjState,
    supports_syncobj_eventfd,
};

use crate::compositor_state::HeadlessState;

#[derive(Default)]
pub(crate) struct DrmSyncobj {
    state: Option<DrmSyncobjState>,
    loop_handle: Option<LoopHandle<'static, HeadlessState>>,
}

impl DrmSyncobjHandler for HeadlessState {
    fn drm_syncobj_state(&mut self) -> Option<&mut DrmSyncobjState> {
        self.syncobj.state.as_mut()
    }
}

impl HeadlessState {
    pub(crate) fn advertise_syncobj(
        &mut self,
        (device, loop_handle): (DrmDeviceFd, LoopHandle<'static, Self>),
    ) {
        if supports_syncobj_eventfd(&device) {
            self.syncobj.state = Some(DrmSyncobjState::new::<Self>(&self.display, device));
            self.syncobj.loop_handle = Some(loop_handle);
        }
    }
}

pub(crate) fn wait_for_acquire_point(
    state: &mut HeadlessState,
    _display: &DisplayHandle,
    surface: &WlSurface,
) {
    let Some(loop_handle) = state.syncobj.loop_handle.clone() else {
        return;
    };
    let Some(acquire_point) = pending_acquire_point(surface) else {
        return;
    };
    let Some(client) = surface.client() else {
        return;
    };
    let Ok((blocker, source)) = acquire_point.generate_blocker() else {
        return;
    };
    let inserted = loop_handle.insert_source(source, move |(), (), state| {
        let display = state.display.clone();
        state
            .client_compositor_state(&client)
            .blocker_cleared(state, &display);
        Ok(())
    });
    if inserted.is_ok() {
        add_blocker(surface, blocker);
    }
}

fn pending_acquire_point(surface: &WlSurface) -> Option<DrmSyncPoint> {
    with_states(surface, |states| {
        let has_new_buffer = matches!(
            states
                .cached_state
                .get::<SurfaceAttributes>()
                .pending()
                .buffer,
            Some(BufferAssignment::NewBuffer(_))
        );
        has_new_buffer
            .then(|| {
                states
                    .cached_state
                    .get::<DrmSyncobjCachedState>()
                    .pending()
                    .acquire_point
                    .clone()
            })
            .flatten()
    })
}
