use std::sync::mpsc::Sender;

use bon::Builder;
use smithay::backend::drm::DrmDeviceFd;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::wayland::drm_syncobj::{DrmSyncobjHandler, DrmSyncobjState, supports_syncobj_eventfd};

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
