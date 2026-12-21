use std::sync::mpsc::Sender;

use bon::Builder;
use smithay::backend::drm::DrmDeviceFd;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{DisplayHandle, Resource};
use smithay::wayland::compositor::{
    BufferAssignment, CompositorHandler, SurfaceAttributes, add_blocker, with_states,
};
use smithay::wayland::dmabuf::get_dmabuf;
use smithay::wayland::drm_syncobj::{
    DrmSyncPoint, DrmSyncobjCachedState, DrmSyncobjHandler, DrmSyncobjState,
    supports_syncobj_eventfd,
};

use crate::compositor_state::HeadlessState;
use crate::disconnected_clients::DisconnectedClients;
use crate::syncobj_sources::SyncobjSources;

#[derive(Builder)]
pub(crate) struct DrmSyncobj {
    state: Option<DrmSyncobjState>,
    loop_handle: Option<LoopHandle<'static, HeadlessState>>,
    #[builder(default)]
    sources: SyncobjSources,
    #[builder(default)]
    disconnected: DisconnectedClients,
}

impl Default for DrmSyncobj {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl DrmSyncobjHandler for HeadlessState {
    fn drm_syncobj_state(&mut self) -> Option<&mut DrmSyncobjState> {
        self.syncobj.state.as_mut()
    }
}

impl DrmSyncobj {
    pub(crate) fn disconnect_reporter(&self) -> Sender<ClientId> {
        self.disconnected.reporter()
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

    pub(crate) fn release_syncobj_sources(&mut self) {
        let disconnected = self.syncobj.disconnected.drain();
        let Some(loop_handle) = self.syncobj.loop_handle.clone() else {
            return;
        };
        disconnected
            .iter()
            .flat_map(|client| self.syncobj.sources.take_client(client))
            .for_each(|token| loop_handle.remove(token));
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
    let key = state.syncobj.sources.reserve_key();
    let client_identifier = client.id();
    let inserted = loop_handle.insert_source(source, move |(), (), state| {
        state.syncobj.sources.forget(&client.id(), key);
        let display = state.display.clone();
        state
            .client_compositor_state(&client)
            .blocker_cleared(state, &display);
        Ok(())
    });
    if let Ok(token) = inserted {
        state
            .syncobj
            .sources
            .record((client_identifier, key), token);
        add_blocker(surface, blocker);
    }
}

fn pending_acquire_point(surface: &WlSurface) -> Option<DrmSyncPoint> {
    with_states(surface, |states| {
        let has_new_dmabuf = matches!(
            &states
                .cached_state
                .get::<SurfaceAttributes>()
                .pending()
                .buffer,
            Some(BufferAssignment::NewBuffer(buffer)) if get_dmabuf(buffer).is_ok()
        );
        has_new_dmabuf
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
