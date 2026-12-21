use std::sync::mpsc::Sender;

use bon::Builder;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::drm::DrmDeviceFd;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::wayland_server::DisplayHandle;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::{BufferAssignment, SurfaceAttributes, with_states};
use smithay::wayland::dmabuf::get_dmabuf;
use smithay::wayland::drm_syncobj::{
    DrmSyncPoint, DrmSyncobjCachedState, DrmSyncobjHandler, DrmSyncobjState,
    supports_syncobj_eventfd,
};

use crate::commit_blockers::hold_commit;
use crate::compositor_state::HeadlessState;
use crate::disconnected_clients::DisconnectedClients;
use crate::syncobj_sources::SyncobjSources;

#[derive(Builder)]
pub(crate) struct DrmSyncobj {
    state: Option<DrmSyncobjState>,
    loop_handle: Option<LoopHandle<'static, HeadlessState>>,
    #[builder(default)]
    pub(crate) sources: SyncobjSources,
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
    pub(crate) fn loop_handle(&self) -> Option<LoopHandle<'static, HeadlessState>> {
        self.loop_handle.clone()
    }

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
            self.use_loop_handle(loop_handle);
        }
    }

    pub(crate) fn use_loop_handle(&mut self, loop_handle: LoopHandle<'static, Self>) {
        self.syncobj.loop_handle = Some(loop_handle);
    }

    pub(crate) fn release_syncobj_sources(&mut self) {
        let disconnected = self.syncobj.disconnected.drain();
        let Some(loop_handle) = self.syncobj.loop_handle() else {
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
    if let Some(blocker) =
        pending_acquire_point(surface).and_then(|point| point.generate_blocker().ok())
    {
        hold_commit(state, surface, blocker);
    }
}

pub(crate) fn pending_dmabuf(surface: &WlSurface) -> Option<Dmabuf> {
    with_states(surface, |states| {
        match &states
            .cached_state
            .get::<SurfaceAttributes>()
            .pending()
            .buffer
        {
            Some(BufferAssignment::NewBuffer(buffer)) => get_dmabuf(buffer).ok().cloned(),
            _ => None,
        }
    })
}

pub(crate) fn pending_acquire_point(surface: &WlSurface) -> Option<DrmSyncPoint> {
    pending_dmabuf(surface)?;
    with_states(surface, |states| {
        states
            .cached_state
            .get::<DrmSyncobjCachedState>()
            .pending()
            .acquire_point
            .clone()
    })
}
