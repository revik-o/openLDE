use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

const OPEN_POPUP_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Builder, Clone, Debug)]
pub(crate) struct PopupSite {
    compositor: WlCompositor,
    shell: XdgWmBase,
    shared_memory: WlShm,
    seat: Option<WlSeat>,
    connection: ClientConnection,
    pointer_logs: SurfaceLogs<PointerEvent>,
    serials: LatestSerial,
}

impl PopupSite {
    pub(crate) fn open(
        &self,
        (parent, request): (&XdgSurface, &PopupRequest),
    ) -> Result<TestPopup, TestClientError> {
        let deadline = Instant::now() + OPEN_POPUP_TIMEOUT;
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
        let positioner = Self::positioner(&self.shell, request, &handle);
        let popup = shell_surface.get_popup(
            Some(parent),
            &positioner,
            &handle,
            Arc::clone(&configuration),
        );
        positioner.destroy();
        let objects = PopupObjects::builder()
            .surface(surface.clone())
            .shell_surface(shell_surface)
            .popup(popup.clone())
            .build();
        let opened = TestPopup::builder()
            .objects(objects)
            .configuration(configuration)
            .pointer_log(EventLog::default())
            .queue(Mutex::new(queue))
            .build();
        opened.watch_pointer(&self.pointer_logs);
        self.grab(&popup, request)?;
        surface.commit();
        opened.wait_until_mapped(deadline)?;
        Ok(opened)
    }

    fn configuration(surface: &WlSurface, request: &PopupRequest) -> WindowConfiguration {
        WindowConfiguration::builder()
            .surface(surface.clone())
            .colour(request.colour())
            .opaque_buffer(false)
            .requested_size(request.size())
            .build()
    }

    fn positioner(
        shell: &XdgWmBase,
        request: &PopupRequest,
        handle: &QueueHandle<WindowDispatch>,
    ) -> XdgPositioner {
        let positioner = shell.create_positioner(handle, ());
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
