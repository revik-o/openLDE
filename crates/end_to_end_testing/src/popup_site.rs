use std::sync::{Arc, Mutex};
use std::time::Instant;

use bon::Builder;
use wayland_client::QueueHandle;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_shm::WlShm;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::shell::client::xdg_popup::XdgPopup;
use wayland_protocols::xdg::shell::client::xdg_positioner::XdgPositioner;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use crate::connection_wait::ClientConnection;
use crate::deadlines::OPEN_POPUP_DEADLINE;
use crate::event_log::EventLog;
use crate::latest_serial::LatestSerial;
use crate::object_queue::ObjectQueue;
use crate::pointer_event::PointerEvent;
use crate::popup_objects::PopupObjects;
use crate::popup_request::PopupRequest;
use crate::surface_logs::SurfaceLogs;
use crate::test_client_error::TestClientError;
use crate::test_popup::TestPopup;
use crate::window_configuration::WindowConfiguration;
use crate::window_dispatch::{WindowDispatch, missing_global};

#[derive(Builder, Clone, Debug)]
pub(crate) struct PopupSite {
    compositor: WlCompositor,
    shell: XdgWmBase,
    shared_memory: WlShm,
    seat: Option<WlSeat>,
    connection: ClientConnection,
    pointer_logs: SurfaceLogs<PointerEvent>,
    key_logs: SurfaceLogs<(u32, bool)>,
    serials: LatestSerial,
}

impl PopupSite {
    pub(crate) fn open(
        &self,
        parent: &XdgSurface,
        request: &PopupRequest,
    ) -> Result<TestPopup, TestClientError> {
        let deadline = Instant::now() + OPEN_POPUP_DEADLINE;
        let queue = ObjectQueue::new(
            &self.connection,
            WindowDispatch::builder()
                .shared_memory(self.shared_memory.clone())
                .build(),
        );
        let handle = queue.handle();
        let surface = self.compositor.create_surface(&handle, ());
        let configuration = Arc::new(Mutex::new(Self::configuration(&surface, request)));
        let shell_surface =
            self.shell
                .get_xdg_surface(&surface, &handle, Arc::clone(&configuration));
        let positioner = self.positioner(request, &handle);
        let popup = shell_surface.get_popup(
            Some(parent),
            &positioner,
            &handle,
            Arc::clone(&configuration),
        );
        positioner.destroy();
        Self::describe(&shell_surface, request);
        let objects = PopupObjects::builder()
            .surface(surface.clone())
            .shell_surface(shell_surface)
            .popup(popup.clone())
            .build();
        let opened = TestPopup::builder()
            .objects(objects)
            .configuration(configuration)
            .pointer_log(EventLog::default())
            .key_log(EventLog::default())
            .popup_site(self.clone())
            .queue(Mutex::new(queue))
            .build();
        self.watch_input(&opened);
        self.grab(&popup, request)?;
        surface.commit();
        opened.wait_until_mapped(deadline)?;
        Ok(opened)
    }

    fn watch_input(&self, popup: &TestPopup) {
        popup.watch_pointer(&self.pointer_logs);
        popup.watch_keys(&self.key_logs);
    }

    fn configuration(surface: &WlSurface, request: &PopupRequest) -> WindowConfiguration {
        WindowConfiguration::builder()
            .surface(surface.clone())
            .colour(request.colour())
            .opaque_buffer(false)
            .requested_size(request.size())
            .build()
    }

    pub(crate) fn positioner(
        &self,
        request: &PopupRequest,
        handle: &QueueHandle<WindowDispatch>,
    ) -> XdgPositioner {
        let positioner = self.shell.create_positioner(handle, ());
        let anchor = request.anchor_rectangle();
        let (width, height) = request.size();
        positioner.set_size(wire(width), wire(height));
        positioner.set_anchor_rect(
            wire(anchor.x),
            wire(anchor.y),
            wire(anchor.width),
            wire(anchor.height),
        );
        positioner.set_anchor(request.anchor().to_wire());
        positioner.set_gravity(request.gravity().to_wire());
        positioner.set_constraint_adjustment(request.constraint_adjustment().to_wire());
        positioner
    }

    fn describe(shell_surface: &XdgSurface, request: &PopupRequest) {
        if let Some(geometry) = request.window_geometry() {
            shell_surface.set_window_geometry(
                wire(geometry.x),
                wire(geometry.y),
                wire(geometry.width),
                wire(geometry.height),
            );
        }
    }

    fn grab(&self, popup: &XdgPopup, request: &PopupRequest) -> Result<(), TestClientError> {
        if request.grab() {
            let seat = self
                .seat
                .as_ref()
                .ok_or_else(|| missing_global("wl_seat"))?;
            popup.grab(seat, self.serials.get());
        }
        Ok(())
    }
}

pub(crate) fn wire(value: u32) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}
