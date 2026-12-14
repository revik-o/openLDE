use std::sync::{Arc, OnceLock};

use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;
use wayland_protocols::wp::viewporter::client::wp_viewporter::{
    Request as ViewporterRequest, WpViewporter,
};

use crate::ignored_events::create_ignoring_events;
use crate::test_client_error::TestClientError;
use crate::window_dispatch::missing_global;

#[derive(Clone, Debug, Default)]
pub(crate) struct SurfaceViewport {
    viewporter: Option<WpViewporter>,
    viewport: Arc<OnceLock<WpViewport>>,
}

impl SurfaceViewport {
    pub(crate) fn offered_by(viewporter: Option<WpViewporter>) -> Self {
        Self {
            viewporter,
            ..Self::default()
        }
    }

    pub(crate) fn for_surface(&self, surface: &WlSurface) -> Result<&WpViewport, TestClientError> {
        let viewporter = self
            .viewporter
            .as_ref()
            .ok_or_else(|| missing_global("wp_viewporter"))?;
        Ok(self.viewport.get_or_init(|| {
            let request = ViewporterRequest::GetViewport {
                surface: surface.clone(),
            };
            create_ignoring_events(viewporter, request)
        }))
    }

    pub(crate) fn destroy(&self) {
        if let Some(viewport) = self.viewport.get() {
            viewport.destroy();
        }
    }
}
