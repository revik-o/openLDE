use smithay::reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
use smithay::wayland::shell::xdg::ToplevelSurface;
use smithay::wayland::shell::xdg::decoration::XdgDecorationHandler;

use crate::compositor_state::HeadlessState;
use crate::decoration_policy::record;

impl XdgDecorationHandler for HeadlessState {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        choose_mode(&toplevel, Mode::ServerSide);
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: Mode) {
        choose_mode(&toplevel, mode);
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        choose_mode(&toplevel, Mode::ServerSide);
    }

    fn decoration_destroyed(&mut self, toplevel: ToplevelSurface) {
        record(&toplevel, None);
        toplevel.with_pending_state(|state| state.decoration_mode = None);
    }
}

fn choose_mode(toplevel: &ToplevelSurface, mode: Mode) {
    record(toplevel, Some(mode));
    toplevel.with_pending_state(|state| state.decoration_mode = Some(mode));
    if toplevel.is_initial_configure_sent() {
        toplevel.send_configure();
    }
}
