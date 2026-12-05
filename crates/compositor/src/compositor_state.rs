use std::collections::HashMap;
use std::sync::mpsc::Sender;

use bon::Builder;
use smithay::delegate_dispatch2;
use smithay::reexports::wayland_server::DisplayHandle;
use smithay::reexports::wayland_server::backend::ClientData;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Serial;
use smithay::wayland::compositor::{CompositorClientState, CompositorState};
use smithay::wayland::shell::xdg::{
    PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
};
use smithay::wayland::shm::ShmState;

use crate::offscreen_output::OffscreenOutput;
use crate::{CapturedFrame, CompositorError, SurfaceIdentifier, SurfaceSnapshot};

pub(crate) enum CompositorRequest {
    SurfaceSnapshots(Sender<Vec<SurfaceSnapshot>>),
    RenderFrame(Sender<Result<CapturedFrame, CompositorError>>),
}

#[derive(Builder)]
pub(crate) struct HeadlessState {
    pub(crate) compositor: CompositorState,
    shell: XdgShellState,
    pub(crate) shared_memory: ShmState,
    pub(crate) surfaces: HashMap<WlSurface, SurfaceIdentifier>,
    pub(crate) next_identifier: u64,
    offscreen: OffscreenOutput,
}

impl HeadlessState {
    pub(crate) fn new(display: &DisplayHandle, offscreen: OffscreenOutput) -> Self {
        Self::builder()
            .compositor(CompositorState::new::<Self>(display))
            .shell(XdgShellState::new::<Self>(display))
            .shared_memory(ShmState::new::<Self>(display, vec![]))
            .surfaces(HashMap::new())
            .next_identifier(0)
            .offscreen(offscreen)
            .build()
    }

    pub(crate) fn answer(&self, request: CompositorRequest) {
        match request {
            CompositorRequest::SurfaceSnapshots(reply) => {
                let _ = reply.send(self.surface_snapshots());
            }
            CompositorRequest::RenderFrame(reply) => {
                let _ = reply.send(self.offscreen.render());
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct HeadlessClient {
    pub(crate) compositor: CompositorClientState,
}

impl ClientData for HeadlessClient {}
impl XdgShellHandler for HeadlessState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.shell
    }
    fn new_toplevel(&mut self, _surface: ToplevelSurface) {}
    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}
    fn grab(&mut self, _surface: PopupSurface, _seat: WlSeat, _serial: Serial) {}
    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
    }
}
delegate_dispatch2!(HeadlessState);
