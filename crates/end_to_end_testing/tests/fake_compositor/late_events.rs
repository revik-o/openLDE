use bon::Builder;
use wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel;
use wayland_protocols::xdg::shell::server::xdg_wm_base::XdgWmBase;
use wayland_server::protocol::wl_buffer::WlBuffer;
use wayland_server::protocol::wl_output::WlOutput;
use wayland_server::protocol::wl_pointer::WlPointer;
use wayland_server::protocol::wl_surface::WlSurface;

use super::outputs::send_update;

const PING_SERIAL: u32 = 7;
const ENTER_SERIAL: u32 = 11;
const ENTER_POSITION: (f64, f64) = (3.0, 4.0);

#[derive(Builder)]
pub struct LateEvents {
    #[builder(default)]
    pub shells: Vec<XdgWmBase>,
    #[builder(default)]
    pub toplevels: Vec<XdgToplevel>,
    #[builder(default)]
    pub buffers: Vec<WlBuffer>,
    #[builder(default)]
    pub outputs: Vec<WlOutput>,
    #[builder(default)]
    pub pointers: Vec<WlPointer>,
    #[builder(default)]
    pub subsurfaces: Vec<WlSurface>,
}

impl LateEvents {
    pub fn send_window_events(&self) {
        self.shells.iter().for_each(|shell| shell.ping(PING_SERIAL));
        self.toplevels.iter().for_each(XdgToplevel::close);
    }

    pub fn release_buffers(&self) {
        self.buffers.iter().for_each(WlBuffer::release);
    }

    pub fn point_at_subsurfaces(&self) {
        let (x, y) = ENTER_POSITION;
        self.pointers.iter().for_each(|pointer| {
            self.subsurfaces
                .iter()
                .for_each(|surface| pointer.enter(ENTER_SERIAL, surface, x, y));
        });
    }

    pub fn update_outputs(&self) {
        self.outputs.iter().for_each(send_update);
    }
}
