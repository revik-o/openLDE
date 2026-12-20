use bon::Builder;
use openlde_window_management::OutputRecord;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::egl::EGLDevice;
use smithay::backend::input::InputEvent;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::backend::renderer::{Color32F, ImportDma};
use smithay::backend::winit::{
    WinitEventLoop, WinitGraphicsBackend, WinitInput, init_from_attributes,
};
use smithay::reexports::wayland_server::ListeningSocket;
use smithay::reexports::winit::dpi::LogicalSize;
use smithay::reexports::winit::window::WindowAttributes;
use smithay::utils::{Physical, Rectangle, Size, Transform};

use crate::CompositorError;
use crate::backend_loop::{BackendInputs, BackendLoop, MessageHandler};
use crate::compositor_state::HeadlessState;
use crate::host_following::follow_host;
use crate::host_view::HostView;
use crate::input_action::InputAction;
use crate::render_list::render_list;
use crate::scene::Scene;
use crate::screen_bounds::ScreenBounds;

const WINDOW_TITLE: &str = "openLDE";
const WINDOW_WIDTH: f64 = 1280.0;
const WINDOW_HEIGHT: f64 = 800.0;

type HostBackend = WinitGraphicsBackend<GlesRenderer>;
type Drawn = (Size<i32, Physical>, f64);
type Tracked = (OutputDamageTracker, Drawn);
type Damage = Option<Vec<Rectangle<i32, Physical>>>;
type Painted = (Damage, RenderElementStates);

pub(crate) enum HostMessage {
    ContentChanged,
    FocusLost,
    HostResized,
    Input(InputEvent<WinitInput>),
    RedrawDue,
}

pub(crate) type NestedBackend = BackendLoop<HostWindow>;

#[derive(Builder)]
pub(crate) struct HostWindow {
    backend: HostBackend,
    background: Color32F,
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
            follow_host(event_loop, host_events, sender)?;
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
            HostMessage::ContentChanged => self.backend.window().request_redraw(),
            HostMessage::HostResized => {
                self.follow_window(state);
                self.backend.window().request_redraw();
            }
            HostMessage::Input(input) => {
                let action = InputAction::from_backend(&input, state.host_view());
                self.forward(state, action);
            }
            HostMessage::FocusLost => self.forward(state, Some(InputAction::ReleaseHeld)),
            HostMessage::RedrawDue => return self.draw(state),
        }
        Ok(())
    }
}

impl HostWindow {
    fn output_record(&self) -> Result<OutputRecord, CompositorError> {
        let view = HostView {
            scale: self.backend.scale_factor(),
        };
        view.output_record(self.backend.window_size())
    }

    fn follow_window(&self, state: &mut HeadlessState) {
        let _ = self
            .output_record()
            .and_then(|record| state.follow_output(record));
    }

    fn forward(&self, state: &mut HeadlessState, action: Option<InputAction>) {
        let before = state.visible_state();
        if let Some(action) = action {
            let _ = state.apply_input(action);
        }
        if state.visible_state() != before {
            self.backend.window().request_redraw();
        }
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
        let scale = state.host_view().scale;
        let (mut tracker, age) = self
            .tracked
            .take()
            .filter(|(_, (drawn_size, drawn_scale))| {
                *drawn_size == size && drawn_scale.total_cmp(&scale).is_eq()
            })
            .map_or_else(
                || {
                    let tracker = OutputDamageTracker::new(size, scale, Transform::Flipped180);
                    (tracker, 0)
                },
                |(tracker, _)| (tracker, self.bound_buffer_age()),
            );
        let bounds = ScreenBounds::builder()
            .origin((0, 0))
            .size(size)
            .scale(scale)
            .build();
        let (damage, states) = self.paint((&mut tracker, age), (&state.scene(), bounds))?;
        self.tracked = Some((tracker, (size, scale)));
        self.backend
            .submit(damage.as_deref())
            .map_err(|_| CompositorError::Unavailable)?;
        state.send_primary_frame_feedback(&states);
        Ok(())
    }

    fn bound_buffer_age(&mut self) -> usize {
        let bound = self.backend.bind().is_ok();
        bound
            .then(|| self.backend.buffer_age())
            .flatten()
            .unwrap_or(0)
    }

    fn paint(
        &mut self,
        (tracker, age): (&mut OutputDamageTracker, usize),
        (scene, bounds): (&Scene, ScreenBounds),
    ) -> Result<Painted, CompositorError> {
        let (renderer, mut target) = self
            .backend
            .bind()
            .map_err(|_| CompositorError::Unavailable)?;
        let elements = render_list(renderer, scene, bounds);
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
    let window = HostWindow::builder()
        .backend(backend)
        .background(background)
        .build();
    Ok((window, host_events))
}
