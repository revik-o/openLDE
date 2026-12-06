use std::sync::{Arc, Mutex};

use bon::Builder;
use wayland_client::QueueHandle;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::{
    Mode, ZxdgToplevelDecorationV1,
};
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::decoration_preference::DecorationPreference;
use crate::window_configuration::WindowConfiguration;
use crate::window_dispatch::WindowDispatch;

#[derive(Builder)]
pub(crate) struct DecorationNegotiation {
    toplevel: XdgToplevel,
    queue: QueueHandle<WindowDispatch>,
    configuration: Arc<Mutex<WindowConfiguration>>,
    preference: DecorationPreference,
}

impl DecorationNegotiation {
    pub(crate) fn start(&self, globals: &WindowDispatch) -> Option<ZxdgToplevelDecorationV1> {
        let requested = match self.preference {
            DecorationPreference::NotNegotiated => return None,
            DecorationPreference::NoPreference => None,
            DecorationPreference::ServerSide => Some(Mode::ServerSide),
            DecorationPreference::ClientSide => Some(Mode::ClientSide),
        };
        let decoration = globals.decoration_manager()?.get_toplevel_decoration(
            &self.toplevel,
            &self.queue,
            Arc::clone(&self.configuration),
        );
        requested
            .into_iter()
            .for_each(|mode| decoration.set_mode(mode));
        Some(decoration)
    }
}
