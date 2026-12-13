use bon::Builder;
use openlde_window_management::OutputRecord;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::egl::EGLDevice;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::backend::renderer::{Color32F, ImportDma};
use smithay::backend::winit::{WinitEventLoop, WinitGraphicsBackend, init_from_attributes};
use smithay::reexports::wayland_server::ListeningSocket;
use smithay::reexports::winit::dpi::LogicalSize;
use smithay::reexports::winit::window::WindowAttributes;
use smithay::utils::{Physical, Rectangle, Size, Transform};

use crate::CompositorError;
use crate::backend_loop::{BackendInputs, BackendLoop, MessageHandler};
use crate::compositor_state::HeadlessState;
use crate::host_following::follow_host;
use crate::host_view::HostView;
use crate::render_list::render_list;
use crate::scene::Scene;

const WINDOW_TITLE: &str = "openLDE";
const WINDOW_WIDTH: f64 = 1280.0;
const WINDOW_HEIGHT: f64 = 800.0;

type HostBackend = WinitGraphicsBackend<GlesRenderer>;
type Tracked = (OutputDamageTracker, Size<i32, Physical>);
type Damage = Option<Vec<Rectangle<i32, Physical>>>;
type Painted = (Damage, RenderElementStates);

#[derive(Clone, Copy)]
pub(crate) enum HostMessage {
    ContentChanged,
    RedrawDue,
}

pub(crate) type NestedBackend = BackendLoop<HostWindow>;

#[derive(Builder)]
pub(crate) struct HostWindow {
    backend: HostBackend,
    background: Color32F,
    view: HostView,
    tracked: Option<Tracked>,
}

impl NestedBackend {
    pub(crate) fn start(
        socket: ListeningSocket,
        inputs: BackendInputs<'_>,
    ) -> Result<Self, CompositorError> {
        let (window, host_events) = open_window(inputs.0.background())?;
        let record = window.output_record()?;
        Self::serve(socket, inputs, |event_loop, state, sender| {
            let mut window = window;
            window.advertise_dmabuf(state)?;
            state.connect_output(record)?;
            follow_host(event_loop, (host_events, window.view), sender)?;
            Ok(window)
        })
    }
}

impl MessageHandler for HostWindow {
    type Message = HostMessage;

    const CONTENT_CHANGED: HostMessage = HostMessage::ContentChanged;

    fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        self.backend.renderer().import_dmabuf(dmabuf, None).is_ok()
    }

    fn handle(
        &mut self,
        message: HostMessage,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        match message {
            HostMessage::ContentChanged => {
                self.backend.window().request_redraw();
                Ok(())
            }
            HostMessage::RedrawDue => self.draw(state),
        }
    }
}

impl HostWindow {
    fn output_record(&self) -> Result<OutputRecord, CompositorError> {
        self.view.output_record(self.backend.window_size())
    }

    fn advertise_dmabuf(&mut self, state: &mut HeadlessState) -> Result<(), CompositorError> {
        let renderer = self.backend.renderer();
        let formats = renderer.dmabuf_formats();
        let render_node = EGLDevice::device_for_display(renderer.egl_context().display())
            .and_then(|device| device.try_get_render_node())
            .ok()
            .flatten();
        state.advertise_dmabuf(render_node.map(|node| node.dev_id()), formats)
    }

    fn draw(&mut self, state: &mut HeadlessState) -> Result<(), CompositorError> {
        let size = self.backend.window_size();
        let scale = self.view.scale;
        let (mut tracker, age) = self
            .tracked
            .take()
            .filter(|(_, drawn_size)| *drawn_size == size)
            .map_or_else(
                || {
                    let tracker = OutputDamageTracker::new(size, scale, Transform::Flipped180);
                    (tracker, 0)
                },
                |(tracker, _)| (tracker, self.backend.buffer_age().unwrap_or(0)),
            );
        let (damage, states) = self.paint((&mut tracker, age), &state.scene())?;
        self.tracked = Some((tracker, size));
        self.backend
            .submit(damage.as_deref())
            .map_err(|_| CompositorError::Unavailable)?;
        state.send_primary_frame_feedback(&states);
        Ok(())
    }

    fn paint(
        &mut self,
        (tracker, age): (&mut OutputDamageTracker, usize),
        scene: &Scene,
    ) -> Result<Painted, CompositorError> {
        let scale = self.view.scale;
        let (renderer, mut target) = self
            .backend
            .bind()
            .map_err(|_| CompositorError::Unavailable)?;
        let elements = render_list(renderer, scene, scale);
        let drawn = tracker
            .render_output(renderer, &mut target, age, &elements, self.background)
            .map_err(|_| CompositorError::Unavailable)?;
        Ok((drawn.damage.cloned(), drawn.states))
    }
}

fn open_window(background: Color32F) -> Result<(HostWindow, WinitEventLoop), CompositorError> {
    let attributes = WindowAttributes::default()
        .with_surface_size(LogicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT))
        .with_title(WINDOW_TITLE);
    let (backend, host_events) = init_from_attributes::<GlesRenderer>(attributes)
        .map_err(|_| CompositorError::Unavailable)?;
    backend.window().set_cursor_visible(false);
    let view = HostView {
        scale: backend.scale_factor(),
    };
    let window = HostWindow::builder()
        .view(view)
        .backend(backend)
        .background(background)
        .build();
    Ok((window, host_events))
}
