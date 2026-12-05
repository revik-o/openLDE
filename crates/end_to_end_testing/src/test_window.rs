use std::sync::{Arc, Mutex};

use bon::Builder;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Proxy, QueueHandle};
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::test_client_error::TestClientError;
use crate::window_configuration::WindowConfiguration;
use crate::window_dispatch::WindowDispatch;
use crate::window_request::WindowRequest;

#[derive(Debug, Builder)]
struct WindowObjects {
    surface: WlSurface,
    shell_surface: XdgSurface,
    toplevel: XdgToplevel,
}

#[derive(Debug)]
pub struct TestWindow {
    objects: WindowObjects,
    configuration: Arc<Mutex<WindowConfiguration>>,
}

impl TestWindow {
    pub(crate) fn create(
        globals: &WindowDispatch,
        queue: &QueueHandle<WindowDispatch>,
        request: &WindowRequest,
    ) -> Result<Self, TestClientError> {
        let (compositor, shell) = globals.surface_globals()?;
        let surface = compositor.create_surface(queue, ());
        let configuration = WindowConfiguration::builder()
            .surface(surface.clone())
            .colour(request.colour())
            .requested_size((request.width(), request.height()))
            .build();
        let configuration = Arc::new(Mutex::new(configuration));
        let shell_surface = shell.get_xdg_surface(&surface, queue, Arc::clone(&configuration));
        let toplevel = shell_surface.get_toplevel(queue, Arc::clone(&configuration));
        toplevel.set_title(request.title().to_owned());
        toplevel.set_app_id(request.application_identifier().to_owned());
        surface.commit();
        let objects = WindowObjects::builder()
            .surface(surface)
            .shell_surface(shell_surface)
            .toplevel(toplevel)
            .build();
        Ok(Self {
            objects,
            configuration,
        })
    }

    pub fn latest_configure_size(&self) -> Option<(i32, i32)> {
        WindowConfiguration::lock(&self.configuration).latest_size()
    }

    pub fn close_requested(&self) -> bool {
        WindowConfiguration::lock(&self.configuration).close_requested()
    }

    pub(crate) fn is_mapped(&self) -> bool {
        WindowConfiguration::lock(&self.configuration).is_mapped()
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        self.objects.toplevel.destroy();
        self.objects.shell_surface.destroy();
        self.objects.surface.destroy();
        if let Some(backend) = self.objects.surface.backend().upgrade() {
            let _ = backend.flush();
        }
    }
}
