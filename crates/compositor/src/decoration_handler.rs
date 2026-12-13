use smithay::backend::renderer::utils::with_renderer_surface_state;
use smithay::reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::{
    Error as DecorationError, Mode, ZxdgToplevelDecorationV1,
};
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::shell::xdg::ToplevelSurface;
use smithay::wayland::shell::xdg::decoration::XdgDecorationHandler;

use crate::compositor_state::HeadlessState;
use crate::decoration_policy::record;

impl XdgDecorationHandler for HeadlessState {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        match self.forbidden_decoration(toplevel.wl_surface()) {
            Some(decoration) => decoration.post_error(
                DecorationError::UnconfiguredBuffer,
                "the toplevel already has a buffer",
            ),
            None => choose_mode(&toplevel, Mode::ServerSide),
        }
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: Mode) {
        choose_mode(&toplevel, mode);
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        choose_mode(&toplevel, Mode::ServerSide);
    }

    fn decoration_destroyed(&mut self, toplevel: ToplevelSurface) {
        record(&toplevel, None);
    }
}

impl HeadlessState {
    fn forbidden_decoration(&self, surface: &WlSurface) -> Option<ZxdgToplevelDecorationV1> {
        let mapped = with_renderer_surface_state(surface, |state| state.buffer().is_some());
        if mapped != Some(true) {
            return None;
        }
        let client = surface.client()?;
        let mut identifiers = Vec::new();
        let _ = self
            .display
            .backend_handle()
            .with_all_objects_for(client.id(), |identifier| identifiers.push(identifier));
        identifiers
            .into_iter()
            .filter_map(|identifier| {
                ZxdgToplevelDecorationV1::from_id(&self.display, identifier).ok()
            })
            .find(is_new_in_version_one)
    }
}

fn is_new_in_version_one(decoration: &ZxdgToplevelDecorationV1) -> bool {
    decoration.version() == 1 && decoration.data::<ToplevelSurface>().is_none()
}

fn choose_mode(toplevel: &ToplevelSurface, mode: Mode) {
    record(toplevel, Some(mode));
    toplevel.with_pending_state(|state| state.decoration_mode = Some(mode));
    if toplevel.is_initial_configure_sent() {
        toplevel.send_configure();
    }
}
