use std::time::Instant;

use wayland_client::Connection;

use crate::object_queue::ObjectQueue;
use crate::registry_watch::RegistryWatch;
use crate::test_client_error::TestClientError;
use crate::test_window::TestWindow;
use crate::window_dispatch::WindowDispatch;
use crate::window_request::WindowRequest;

#[derive(Debug)]
pub(crate) struct WindowQueue {
    objects: ObjectQueue<WindowDispatch>,
}

impl WindowQueue {
    pub(crate) fn initialize(
        registry_watch: &RegistryWatch,
        connection: &Connection,
        deadline: Instant,
    ) -> Result<Self, TestClientError> {
        let mut objects = ObjectQueue::new(connection, WindowDispatch::builder().build());
        objects.synchronize(deadline)?;
        let handle = objects.handle();
        objects
            .mutable_state()
            .bind_globals(registry_watch, &handle);
        objects.state().surface_globals()?;
        objects.state().shared_memory()?;
        Ok(Self { objects })
    }

    pub(crate) fn open_window(
        &mut self,
        request: &WindowRequest,
        deadline: Instant,
    ) -> Result<TestWindow, TestClientError> {
        let window = TestWindow::create(self.objects.state(), &self.objects.handle(), request)?;
        self.objects.wait_until(deadline, |state| {
            state.take_error()?;
            Ok(window.is_mapped())
        })?;
        self.objects.synchronize(deadline)?;
        self.objects.mutable_state().take_error()?;
        Ok(window)
    }

    pub(crate) fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        self.objects.dispatch_pending()?;
        self.objects.mutable_state().take_error()
    }
}
