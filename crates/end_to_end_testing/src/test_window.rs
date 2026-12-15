use std::sync::{Arc, Mutex};

use bon::Builder;
use wayland_client::{Proxy, QueueHandle};

use crate::decoration_mode::DecorationMode;
use crate::decoration_negotiation::DecorationNegotiation;
use crate::event_log::EventLog;
use crate::frame_requests::FrameRequests;
use crate::pointer_event::PointerEvent;
use crate::popup_request::PopupRequest;
use crate::popup_site::PopupSite;
use crate::presentation_feedback::PresentationFeedback;
use crate::selection_endpoint::SelectionEndpoint;
use crate::selections::Selections;
use crate::surface_viewport::SurfaceViewport;
use crate::test_client_error::TestClientError;
use crate::test_popup::TestPopup;
use crate::test_surface::TestSurface;
use crate::window_configuration::{BufferGlobals, WindowConfiguration};
use crate::window_dispatch::WindowDispatch;
use crate::window_objects::WindowObjects;
use crate::window_request::WindowRequest;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct TestWindow {
    objects: WindowObjects,
    configuration: Arc<Mutex<WindowConfiguration>>,
    received_keys: EventLog<(u32, bool)>,
    received_pointer_events: EventLog<PointerEvent>,
    frame_requests: FrameRequests,
    selections: Selections,
    popup_site: PopupSite,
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
            .opaque_buffer(request.opaque_buffer())
            .requested_size((request.width(), request.height()))
            .build();
        let configuration = Arc::new(Mutex::new(configuration));
        let shell_surface = shell.get_xdg_surface(&surface, queue, Arc::clone(&configuration));
        let toplevel = shell_surface.get_toplevel(queue, Arc::clone(&configuration));
        let decoration = DecorationNegotiation::builder()
            .toplevel(toplevel.clone())
            .queue(queue.clone())
            .configuration(Arc::clone(&configuration))
            .preference(request.decoration())
            .build()
            .start(globals);
        request.describe((&shell_surface, &toplevel));
        surface.commit();
        let objects = WindowObjects::builder()
            .surface(surface)
            .viewport(SurfaceViewport::offered_by(globals.viewporter().cloned()))
            .shell_surface(shell_surface)
            .toplevel(toplevel)
            .maybe_decoration(decoration)
            .build();
        Ok(Self::builder()
            .objects(objects)
            .configuration(configuration)
            .received_keys(EventLog::default())
            .received_pointer_events(EventLog::default())
            .frame_requests(
                FrameRequests::builder()
                    .maybe_presentation(globals.presentation().cloned())
                    .build(),
            )
            .selections(globals.selections().clone())
            .popup_site(globals.popup_site()?)
            .build())
    }

    pub fn open_popup(&self, request: &PopupRequest) -> Result<TestPopup, TestClientError> {
        self.popup_site.open(self.objects.shell_surface(), request)
    }

    pub fn surface(&self) -> TestSurface {
        TestSurface {
            surface: self.objects.surface().clone(),
            viewport: self.objects.viewport().clone(),
        }
    }

    pub fn request_frame_callback(&self) {
        self.frame_requests.request_callback(self.objects.surface());
        self.flush();
    }

    pub fn frame_callback_done(&self) -> bool {
        self.frame_requests.callback_done()
    }

    pub fn request_presentation_feedback(&self) {
        let surface = self.objects.surface();
        self.frame_requests.request_feedback(surface);
        self.flush();
    }

    pub fn presentation_feedback(&self) -> Option<PresentationFeedback> {
        self.frame_requests.feedback()
    }

    pub fn received_keys(&self) -> Vec<(u32, bool)> {
        self.received_keys.snapshot()
    }

    pub fn pointer_events(&self) -> Vec<PointerEvent> {
        self.received_pointer_events.snapshot()
    }

    pub fn set_selection(&self, mime_type: &str, bytes: &[u8]) {
        if let Some(endpoint) = self.selections.clipboard() {
            endpoint.set(mime_type, bytes);
        }
    }

    pub fn offered_mime_types(&self) -> Vec<String> {
        self.selections
            .clipboard()
            .map_or_else(Vec::new, SelectionEndpoint::offered)
    }

    pub fn receive_selection(&self, mime_type: &str) -> Option<Vec<u8>> {
        self.selections.clipboard()?.receive(mime_type)
    }

    pub fn set_primary_selection(&self, mime_type: &str, bytes: &[u8]) {
        self.selections
            .primary()
            .into_iter()
            .for_each(|endpoint| endpoint.set(mime_type, bytes));
    }

    pub fn offered_primary_mime_types(&self) -> Vec<String> {
        match self.selections.primary() {
            Some(endpoint) => endpoint.offered(),
            None => Vec::new(),
        }
    }

    pub fn receive_primary_selection(&self, mime_type: &str) -> Option<Vec<u8>> {
        self.selections
            .primary()
            .and_then(|endpoint| endpoint.receive(mime_type))
    }

    pub fn latest_configure_size(&self) -> Option<(i32, i32)> {
        WindowConfiguration::lock(&self.configuration).latest_size()
    }

    pub fn configured_maximized(&self) -> bool {
        WindowConfiguration::lock(&self.configuration).configured_maximized()
    }

    pub fn maximized_configures(&self) -> Vec<bool> {
        WindowConfiguration::lock(&self.configuration).maximized_configures()
    }

    pub fn configured_decoration_mode(&self) -> Option<DecorationMode> {
        WindowConfiguration::lock(&self.configuration).configured_decoration_mode()
    }

    pub fn close_requested(&self) -> bool {
        WindowConfiguration::lock(&self.configuration).close_requested()
    }

    pub(crate) fn key_log(&self) -> EventLog<(u32, bool)> {
        self.received_keys.clone()
    }

    pub(crate) fn pointer_log(&self) -> EventLog<PointerEvent> {
        self.received_pointer_events.clone()
    }

    pub(crate) fn objects(&self) -> &WindowObjects {
        &self.objects
    }

    pub(crate) fn commit_size(
        &self,
        size: (u32, u32),
        globals: BufferGlobals<'_>,
    ) -> Result<(), TestClientError> {
        WindowConfiguration::lock(&self.configuration).commit_size(size, globals)
    }

    pub(crate) fn is_mapped(&self) -> bool {
        WindowConfiguration::lock(&self.configuration).is_mapped()
    }

    fn flush(&self) {
        if let Some(backend) = self.objects.surface().backend().upgrade() {
            let _ = backend.flush();
        }
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        self.objects.destroy();
        self.flush();
    }
}
