use std::any::Any;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Mutex, PoisonError, Weak};
use std::time::Instant;

use bon::Builder;
use wayland_client::Connection;
use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

use crate::OutputDescription;
use crate::colour::Colour;
use crate::connection_wait::ClientConnection;
use crate::cursor_image::CursorImage;
use crate::cursor_shape::CursorShape;
use crate::deadlines::OPEN_WINDOW_DEADLINE;
use crate::decoration_mode::DecorationMode;
use crate::output_events::OutputEvents;
use crate::presentation_feedback::PresentationFeedback;
use crate::queue_states::QueueStates;
use crate::registry_watch::RegistryWatch;
use crate::resize_edge::ResizeEdge;
use crate::single_pixel_buffer::attach_single_pixel;
use crate::surface_session::SurfaceSession;
use crate::test_client_error::TestClientError;
use crate::test_surface::TestSurface;
use crate::test_window::TestWindow;
use crate::window_dispatch::missing_global;
use crate::window_queue::WindowQueue;
use crate::window_request::WindowRequest;

type ObservedQuery<Answer> =
    fn(&ClientConnection, &RegistryWatch, &QueueStates) -> Result<Answer, TestClientError>;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct TestClient {
    connection: ClientConnection,
    registry_watch: Mutex<Option<RegistryWatch>>,
    window_queue: Option<WindowQueue>,
    queue_states: QueueStates,
}

impl TestClient {
    pub fn connect(socket_path: &Path) -> Result<Self, TestClientError> {
        let stream = UnixStream::connect(socket_path).map_err(TestClientError::InputOutput)?;
        let connection = Connection::from_socket(stream).map_err(TestClientError::Connection)?;
        Ok(Self::builder()
            .connection(ClientConnection::new(connection))
            .registry_watch(Mutex::new(None))
            .queue_states(QueueStates::default())
            .build())
    }

    pub fn outputs(&self) -> Result<Vec<OutputDescription>, TestClientError> {
        self.with_observed_registry(OutputEvents::collect)
    }

    pub fn surface_session(&self) -> Result<SurfaceSession, TestClientError> {
        self.with_observed_registry(SurfaceSession::bind)
    }

    pub fn attach_single_pixel_buffer(
        &self,
        surface: &TestSurface,
        colour: Colour,
    ) -> Result<(), TestClientError> {
        self.with_registry(|connection, watch| {
            attach_single_pixel((connection, watch), surface, colour)
        })
    }

    pub fn registry_states(&self) -> Vec<Weak<dyn Any + Send + Sync>> {
        let mut states: Vec<_> = with_lock(&self.registry_watch, |slot| {
            slot.iter().map(RegistryWatch::weak_state).collect()
        });
        states.extend(self.queue_states.snapshot());
        states
    }

    pub fn global_interfaces(&self) -> Result<Vec<String>, TestClientError> {
        let globals = self.with_registry(|connection, watch| watch.refresh(connection))?;
        Ok(globals.into_iter().map(|global| global.interface).collect())
    }

    pub fn open_window(&mut self, request: &WindowRequest) -> Result<TestWindow, TestClientError> {
        request.validate()?;
        let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
        let watch = self.with_registry(|_, watch| Ok(watch.clone()))?;
        let queue = match &mut self.window_queue {
            Some(queue) => queue,
            vacant => vacant.insert(WindowQueue::initialize(&watch, &self.connection, deadline)?),
        };
        let window = queue.open_window(request, deadline)?;
        queue.observe(&window, &self.queue_states);
        Ok(window)
    }

    pub fn commit_window_size(
        &mut self,
        window: &TestWindow,
        size: (u32, u32),
    ) -> Result<(), TestClientError> {
        match &mut self.window_queue {
            Some(queue) => queue.commit_window_size(window, size),
            None => Err(missing_global("xdg_wm_base")),
        }
    }

    pub fn answer_held_configure(
        &mut self,
        window: &TestWindow,
        shortfall: (i32, i32),
    ) -> Result<(i32, i32), TestClientError> {
        self.pointer_queue()
            .and_then(|queue| queue.answer_held_configure(window, shortfall))
    }

    pub fn dispatch_pending(&mut self) -> Result<(), TestClientError> {
        if let Some(queue) = &mut self.window_queue {
            queue.dispatch_pending()?;
        }
        Ok(())
    }

    pub fn request_move(
        &mut self,
        window: &TestWindow,
        serial: u32,
    ) -> Result<(), TestClientError> {
        self.pointer_queue()?.request_move(window, serial)
    }

    pub fn request_resize(
        &mut self,
        (window, serial): (&TestWindow, u32),
        edge: ResizeEdge,
    ) -> Result<(), TestClientError> {
        self.pointer_queue()?.request_resize((window, serial), edge)
    }

    pub fn request_maximize(&mut self, window: &TestWindow) -> Result<(), TestClientError> {
        self.pointer_queue()?
            .request_state(window, XdgToplevel::set_maximized)
    }

    pub fn request_unmaximize(&mut self, window: &TestWindow) -> Result<(), TestClientError> {
        let queue = self.pointer_queue()?;
        queue.request_state(window, XdgToplevel::unset_maximized)
    }

    pub fn request_remaximize(&mut self, window: &TestWindow) -> Result<(), TestClientError> {
        self.pointer_queue()?.request_state(window, |toplevel| {
            toplevel.unset_maximized();
            toplevel.set_maximized();
        })
    }

    pub fn request_decoration_mode(
        &mut self,
        window: &TestWindow,
        mode: DecorationMode,
    ) -> Result<(), TestClientError> {
        let queue = self.pointer_queue()?;
        queue.request_state(window, |_| window.objects().set_decoration_mode(mode))
    }

    pub fn commit_window_geometry(
        &mut self,
        window: &TestWindow,
        size: (i32, i32),
    ) -> Result<(), TestClientError> {
        let queue = self.pointer_queue()?;
        queue.request_state(window, |_| window.objects().commit_geometry(size))
    }

    pub fn request_fullscreen(&mut self, window: &TestWindow) -> Result<(), TestClientError> {
        self.pointer_queue()?
            .request_state(window, |toplevel| toplevel.set_fullscreen(None))
    }

    pub fn request_unfullscreen(&mut self, window: &TestWindow) -> Result<(), TestClientError> {
        self.pointer_queue()
            .and_then(|queue| queue.request_state(window, XdgToplevel::unset_fullscreen))
    }

    pub fn request_fullscreen_on(
        &mut self,
        window: &TestWindow,
        output_name: &str,
    ) -> Result<(), TestClientError> {
        let queue = self.pointer_queue()?;
        let output = queue.output_named(output_name)?;
        queue.request_state(window, |toplevel| toplevel.set_fullscreen(Some(&output)))
    }

    pub fn latest_press_serial(&self) -> u32 {
        self.read_queue(WindowQueue::latest_press_serial)
    }

    pub fn set_cursor_shape(&mut self, shape: CursorShape) -> Result<(), TestClientError> {
        self.pointer_queue()?.set_cursor_shape(shape)
    }

    pub fn hide_cursor(&mut self) -> Result<(), TestClientError> {
        self.pointer_queue()?.hide_cursor()
    }

    pub fn set_cursor_surface(&mut self) -> Result<(), TestClientError> {
        self.pointer_queue()?.set_cursor_surface()
    }

    pub fn set_cursor_image(&mut self, image: CursorImage) -> Result<(), TestClientError> {
        self.pointer_queue()?.set_cursor_image(image)
    }

    pub fn cursor_outputs(&self) -> Vec<String> {
        self.read_queue(WindowQueue::cursor_outputs)
    }

    pub fn cursor_badge_outputs(&self) -> Vec<String> {
        self.read_queue(WindowQueue::cursor_badge_outputs)
    }

    pub fn destroy_cursor_surface(&mut self) -> Result<(), TestClientError> {
        self.pointer_queue()?.destroy_cursor_surface()
    }

    pub fn cursor_frame_callback_done(&self) -> bool {
        matches!(&self.window_queue, Some(queue) if queue.cursor_frame_callback_done())
    }

    pub fn request_cursor_presentation_feedback(&mut self) -> Result<(), TestClientError> {
        self.pointer_queue()?.request_cursor_presentation_feedback()
    }

    pub fn cursor_presentation_feedback(&self) -> Option<PresentationFeedback> {
        self.read_queue(WindowQueue::cursor_presentation_feedback)
    }

    pub fn keymap_text(&self) -> Option<String> {
        let queue = self.window_queue.as_ref()?;
        queue.keymap_text().map(str::to_owned)
    }

    pub fn keyboard_leave_count(&self) -> usize {
        self.read_queue(WindowQueue::keyboard_leave_count)
    }

    fn read_queue<Value: Default>(&self, read: impl FnOnce(&WindowQueue) -> Value) -> Value {
        self.window_queue.as_ref().map(read).unwrap_or_default()
    }

    fn pointer_queue(&mut self) -> Result<&mut WindowQueue, TestClientError> {
        match &mut self.window_queue {
            Some(queue) => Ok(queue),
            None => Err(missing_global("wl_pointer")),
        }
    }

    fn with_observed_registry<Answer>(
        &self,
        query: ObservedQuery<Answer>,
    ) -> Result<Answer, TestClientError> {
        self.with_registry(|connection, watch| query(connection, watch, &self.queue_states))
    }

    fn with_registry<Answer>(
        &self,
        query: impl FnOnce(&ClientConnection, &RegistryWatch) -> Result<Answer, TestClientError>,
    ) -> Result<Answer, TestClientError> {
        with_lock(&self.registry_watch, |slot| {
            let watch = match slot {
                Some(watch) => watch,
                empty => empty.insert(RegistryWatch::new(&self.connection)?),
            };
            query(&self.connection, watch)
        })
    }
}

fn with_lock<Value, Answer>(
    mutex: &Mutex<Value>,
    access: impl FnOnce(&mut Value) -> Answer,
) -> Answer {
    let mut value = mutex.lock().unwrap_or_else(PoisonError::into_inner);
    access(&mut value)
}
