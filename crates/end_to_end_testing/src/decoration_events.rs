use std::sync::{Arc, Mutex};

use wayland_client::{Connection, Dispatch, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::xdg::decoration::zv1::client::zxdg_decoration_manager_v1::ZxdgDecorationManagerV1;
use wayland_protocols::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::{
    Event as DecorationEvent, Mode, ZxdgToplevelDecorationV1,
};

use crate::decoration_mode::DecorationMode;
use crate::window_configuration::WindowConfiguration;
use crate::window_dispatch::WindowDispatch;

type Configuration = Arc<Mutex<WindowConfiguration>>;

delegate_noop!(WindowDispatch: ignore ZxdgDecorationManagerV1);

impl Dispatch<ZxdgToplevelDecorationV1, Configuration> for WindowDispatch {
    fn event(
        _state: &mut Self,
        _decoration: &ZxdgToplevelDecorationV1,
        event: DecorationEvent,
        configuration: &Configuration,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let DecorationEvent::Configure { mode } = event {
            let configured = match mode {
                WEnum::Value(Mode::ServerSide) => Some(DecorationMode::ServerSide),
                WEnum::Value(Mode::ClientSide) => Some(DecorationMode::ClientSide),
                _ => None,
            };
            if let Some(configured) = configured {
                WindowConfiguration::lock(configuration).record_decoration_mode(configured);
            }
        }
    }
}
