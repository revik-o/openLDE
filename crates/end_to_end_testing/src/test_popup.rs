use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use bon::Builder;

use crate::event_log::EventLog;
use crate::object_queue::ObjectQueue;
use crate::pointer_event::PointerEvent;
use crate::popup_objects::PopupObjects;
use crate::rectangle::Rectangle;
use crate::surface_logs::SurfaceLogs;
use crate::test_client_error::TestClientError;
use crate::window_configuration::WindowConfiguration;
use crate::window_dispatch::WindowDispatch;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct TestPopup {
    objects: PopupObjects,
    configuration: Arc<Mutex<WindowConfiguration>>,
    pointer_log: EventLog<PointerEvent>,
    queue: Mutex<ObjectQueue<WindowDispatch>>,
}

impl TestPopup {
    pub fn configured_rectangle(&self) -> Option<Rectangle> {
        self.refresh();
        let ((x, y), (width, height)) =
            WindowConfiguration::lock(&self.configuration).latest_placement()?;
        Some(Rectangle {
            x: u32::try_from(x).ok()?,
            y: u32::try_from(y).ok()?,
            width: u32::try_from(width).ok()?,
            height: u32::try_from(height).ok()?,
        })
    }

    pub fn dismissed(&self) -> bool {
        self.refresh();
        WindowConfiguration::lock(&self.configuration).close_requested()
    }

    pub fn pointer_events(&self) -> Vec<PointerEvent> {
        self.pointer_log.snapshot()
    }

    pub(crate) fn watch_pointer(&self, logs: &SurfaceLogs<PointerEvent>) {
        logs.watch(self.objects.surface().clone(), self.pointer_log.clone());
    }

    pub(crate) fn wait_until_mapped(&self, deadline: Instant) -> Result<(), TestClientError> {
        let mut queue = self.lock_queue();
        queue
            .wait_until(Some(deadline), |state| {
                state.take_error()?;
                Ok(WindowConfiguration::lock(&self.configuration).is_mapped())
            })
            .map_err(TestClientError::for_window_queue)?;
        queue
            .synchronize(Some(deadline))
            .map_err(TestClientError::for_window_queue)?;
        queue.mutable_state().take_error()
    }

    fn refresh(&self) {
        let _ = self.lock_queue().dispatch_pending();
    }

    fn lock_queue(&self) -> MutexGuard<'_, ObjectQueue<WindowDispatch>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
