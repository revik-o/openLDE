use std::time::{Duration, Instant};

use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::connection_wait::{ClientConnection, synchronize};
use crate::cursor_shape::CursorShape;
use crate::object_queue::ObjectQueue;
use crate::queue_states::QueueStates;
use crate::registry_watch::RegistryWatch;
use crate::test_client_error::TestClientError;
use crate::test_window::TestWindow;
use crate::window_dispatch::{WindowDispatch, missing_global};
use crate::window_objects::WindowObjects;
use crate::window_request::WindowRequest;

const COMMIT_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug)]
pub(crate) struct WindowQueue {
    objects: ObjectQueue<WindowDispatch>,
    windows: Vec<WindowObjects>,
}

impl WindowQueue {
    pub(crate) fn initialize(
        registry_watch: &RegistryWatch,
        connection: &ClientConnection,
        deadline: Instant,
    ) -> Result<Self, TestClientError> {
        synchronize(connection, Some(deadline)).map_err(TestClientError::for_window_queue)?;
        let mut objects = ObjectQueue::new(
            connection,
            WindowDispatch::builder()
                .connection(connection.clone())
                .build(),
        );
        let handle = objects.handle();
        objects
            .mutable_state()
            .bind_globals(registry_watch, &handle);
        let window_queue = Self {
            objects,
            windows: Vec::new(),
        };
        window_queue.objects.state().surface_globals()?;
        window_queue.objects.state().shared_memory()?;
        Ok(window_queue)
    }

    pub(crate) fn open_window(
        &mut self,
        request: &WindowRequest,
        deadline: Instant,
    ) -> Result<TestWindow, TestClientError> {
        let window = TestWindow::create(self.objects.state(), &self.objects.handle(), request)?;
        let surface = window.objects().surface().clone();
        let state = self.objects.mutable_state();
        state
            .keyboard_mutable()
            .logs_mutable()
            .watch(surface.clone(), window.key_log());
        state
            .pointer_mutable()
            .logs_mutable()
            .watch(surface, window.pointer_log());
        self.objects
            .wait_until(Some(deadline), |state| {
                state.take_error()?;
                Ok(window.is_mapped())
            })
            .map_err(TestClientError::for_window_queue)?;
        self.objects
            .synchronize(Some(deadline))
            .map_err(TestClientError::for_window_queue)?;
        self.objects.mutable_state().take_error()?;
        self.windows.push(window.objects().clone());
        Ok(window)
    }

    pub(crate) fn commit_window_size(
        &mut self,
        window: &TestWindow,
        size: (u32, u32),
    ) -> Result<(), TestClientError> {
        let handle = self.objects.handle();
        window.commit_size(size, (self.objects.state().shared_memory()?, &handle))?;
        self.objects
            .synchronize(Some(Instant::now() + COMMIT_TIMEOUT))
            .map_err(TestClientError::for_window_queue)?;
        self.objects.mutable_state().take_error()
    }

    pub(crate) fn observe(&self, window: &TestWindow, queue_states: &QueueStates) {
        if let Some(shell) = self.objects.state().shell() {
            queue_states.observe(shell);
        }
        window.objects().observe(queue_states);
    }

    pub(crate) fn keymap_text(&self) -> Option<&str> {
        self.objects.state().keyboard().keymap_text()
    }

    pub(crate) fn keyboard_leave_count(&self) -> usize {
        self.objects.state().keyboard().leave_count()
    }

    pub(crate) fn set_cursor_shape(&mut self, shape: CursorShape) -> Result<(), TestClientError> {
        let handle = self.objects.handle();
        self.objects.state().request_cursor_shape(shape, &handle)?;
        self.objects.roundtrip()
    }

    pub(crate) fn hide_cursor(&mut self) -> Result<(), TestClientError> {
        self.objects.state().request_hidden_cursor()?;
        self.objects.roundtrip()
    }

    pub(crate) fn set_cursor_surface(&mut self) -> Result<(), TestClientError> {
        let handle = self.objects.handle();
        self.objects.state().request_cursor_surface(&handle)?;
        self.objects.roundtrip()
    }

    pub(crate) fn request_move(
        &mut self,
        window: &TestWindow,
        serial: u32,
    ) -> Result<(), TestClientError> {
        let seat = self
            .objects
            .state()
            .keyboard()
            .seat()
            .ok_or_else(|| missing_global("wl_seat"))?;
        window.objects().toplevel()._move(seat, serial);
        self.objects.roundtrip()
    }

    pub(crate) fn request_state(
        &mut self,
        window: &TestWindow,
        ask: impl FnOnce(&XdgToplevel),
    ) -> Result<(), TestClientError> {
        ask(window.objects().toplevel());
        self.objects.roundtrip()?;
        self.objects.roundtrip()
    }

    pub(crate) fn latest_press_serial(&self) -> u32 {
        self.objects.state().pointer().press_serials().get()
    }

    pub(crate) fn cursor_frame_callback_done(&self) -> bool {
        self.objects.state().cursor_frames().callback_done()
    }

    pub(crate) fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        self.objects
            .dispatch_pending()
            .map_err(TestClientError::for_window_queue)?;
        self.objects.mutable_state().take_error()
    }
}

impl Drop for WindowQueue {
    fn drop(&mut self) {
        self.objects.state().pointer().release();
        self.objects.state().keyboard().release();
        self.windows.iter().for_each(WindowObjects::destroy);
        if let Some(shell) = self.objects.state().shell() {
            shell.destroy();
        }
    }
}
