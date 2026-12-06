use std::sync::{Arc, Mutex};

use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_popup::{Event as PopupEvent, XdgPopup};
use wayland_protocols::xdg::shell::client::xdg_positioner::XdgPositioner;

use crate::window_configuration::WindowConfiguration;
use crate::window_dispatch::WindowDispatch;

type Configuration = Arc<Mutex<WindowConfiguration>>;

delegate_noop!(WindowDispatch: ignore XdgPositioner);

impl Dispatch<XdgPopup, Configuration> for WindowDispatch {
    fn event(
        _state: &mut Self,
        _popup: &XdgPopup,
        event: PopupEvent,
        configuration: &Configuration,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let mut configuration = WindowConfiguration::lock(configuration);
        match event {
            PopupEvent::Configure {
                x,
                y,
                width,
                height,
            } => configuration.stage_placement((x, y), (width, height)),
            PopupEvent::PopupDone => configuration.request_close(),
            _ => {}
        }
    }
}
