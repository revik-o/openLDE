use std::sync::OnceLock;

use bon::Builder;
use smithay::delegate_dispatch2;
use smithay::reexports::wayland_server::backend::ClientData;
use smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DisplayHandle};
use smithay::utils::Serial;
use smithay::wayland::buffer::BufferHandler;
use smithay::wayland::compositor::{CompositorClientState, CompositorHandler, CompositorState};
use smithay::wayland::shell::xdg::{
    PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
};
use smithay::wayland::shm::{ShmHandler, ShmState};

#[derive(Builder)]
pub(crate) struct HeadlessState {
    compositor: CompositorState,
    shell: XdgShellState,
    shared_memory: ShmState,
}

impl HeadlessState {
    pub(crate) fn new(display: &DisplayHandle) -> Self {
        Self::builder()
            .compositor(CompositorState::new::<Self>(display))
            .shell(XdgShellState::new::<Self>(display))
            .shared_memory(ShmState::new::<Self>(display, vec![]))
            .build()
    }
}

#[derive(Default)]
pub(crate) struct HeadlessClient {
    compositor: CompositorClientState,
}

impl ClientData for HeadlessClient {}
impl BufferHandler for HeadlessState {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}
impl CompositorHandler for HeadlessState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        static FALLBACK: OnceLock<CompositorClientState> = OnceLock::new();
        client.get_data::<HeadlessClient>().map_or_else(
            || FALLBACK.get_or_init(CompositorClientState::default),
            |client_state| &client_state.compositor,
        )
    }
    fn commit(&mut self, _surface: &WlSurface) {}
}
impl ShmHandler for HeadlessState {
    fn shm_state(&self) -> &ShmState {
        &self.shared_memory
    }
}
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
