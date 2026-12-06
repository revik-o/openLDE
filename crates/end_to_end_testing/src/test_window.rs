use std::sync::{Arc, Mutex};

use bon::Builder;
use wayland_client::{Proxy, QueueHandle};

use crate::event_log::EventLog;
use crate::frame_requests::FrameRequests;
use crate::pointer_event::PointerEvent;
use crate::presentation_feedback::PresentationFeedback;
use crate::test_client_error::TestClientError;
use crate::window_configuration::WindowConfiguration;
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
        toplevel.set_title(request.title().to_owned());
        toplevel.set_app_id(request.application_identifier().to_owned());
        surface.commit();
        let objects = WindowObjects::builder()
            .surface(surface)
            .shell_surface(shell_surface)
            .toplevel(toplevel)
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
            .build())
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

    pub fn latest_configure_size(&self) -> Option<(i32, i32)> {
        WindowConfiguration::lock(&self.configuration).latest_size()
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
