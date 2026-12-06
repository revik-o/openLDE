use std::cell::RefCell;
use std::sync::mpsc::{Receiver, Sender, channel};

use bon::Builder;
use openlde_configuration::KeyboardLayout;
use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::backend::renderer::Color32F;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::backend::renderer::element::utils::CropRenderElement;
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::backend::winit::{
    WinitEvent, WinitEventLoop, WinitGraphicsBackend, init_from_attributes,
};
use smithay::reexports::calloop::{EventLoop, EventSource, LoopSignal};
use smithay::reexports::wayland_server::ListeningSocket;
use smithay::reexports::winit::dpi::LogicalSize;
use smithay::reexports::winit::window::WindowAttributes;
use smithay::utils::{Physical, Rectangle, Size, Transform};

use crate::CompositorError;
use crate::compositor::serve_clients;
use crate::compositor_state::HeadlessState;
use crate::host_view::{HostView, Shown};
use crate::input_action::InputAction;
use crate::offscreen_output::OffscreenOutput;
use crate::render_list::render_list;
use crate::window_registry::WindowRegistry;

const WINDOW_TITLE: &str = "openLDE";
const OUTPUT_NAME: &str = "NESTED-1";
const WINDOW_WIDTH: f64 = 1280.0;
const WINDOW_HEIGHT: f64 = 800.0;

type HostBackend = WinitGraphicsBackend<GlesRenderer>;
type Tracked = (OutputDamageTracker, Size<i32, Physical>);
type Damage = Option<Vec<Rectangle<i32, Physical>>>;
type Painted = (Damage, RenderElementStates);
type HostSource = (WinitEventLoop, HostView);

thread_local! {
    static WAITING: RefCell<Option<NestedBackend>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy)]
pub(crate) enum HostMessage {
    ContentChanged,
    RedrawDue,
}

#[derive(Builder)]
pub(crate) struct NestedBackend {
    event_loop: EventLoop<'static, HeadlessState>,
    state: HeadlessState,
    window: HostWindow,
    messages: Receiver<HostMessage>,
}

#[derive(Builder)]
pub(crate) struct HostWindow {
    backend: HostBackend,
    background: Color32F,
    output: Shown,
    tracked: Option<Tracked>,
}

pub(crate) struct ParkedBackend;

impl Drop for ParkedBackend {
    fn drop(&mut self) {
        drop(WAITING.try_with(RefCell::take));
    }
}

struct StopOnDrop(LoopSignal);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.stop();
    }
}

impl NestedBackend {
    pub(crate) fn start(
        socket: ListeningSocket,
        offscreen: OffscreenOutput,
        keyboard_layout: &KeyboardLayout,
    ) -> Result<Self, CompositorError> {
        let (window, host_events) = open_window(offscreen.background())?;
        let record = window.output_record()?;
        let (sender, messages) = channel();
        let dispatched = sender.clone();
        let (event_loop, mut state) = serve_clients(socket, offscreen, move || {
            let _ = dispatched.send(HostMessage::ContentChanged);
        })?;
        state.add_keyboard(keyboard_layout)?;
        state.connect_output(record)?;
        follow_host(&event_loop, (host_events, window.view()), sender)?;
        Ok(Self::builder()
            .event_loop(event_loop)
            .state(state)
            .window(window)
            .messages(messages)
            .build())
    }

    pub(crate) fn park(self) -> ParkedBackend {
        WAITING.set(Some(self));
        ParkedBackend
    }

    pub(crate) fn unpark() -> Result<Self, CompositorError> {
        WAITING.take().ok_or(CompositorError::Unavailable)
    }

    pub(crate) fn run_until<Shutdown>(self, shutdown: Shutdown) -> Result<(), CompositorError>
    where
        Shutdown: EventSource<Ret = ()> + 'static,
    {
        let Self {
            mut event_loop,
            mut state,
            mut window,
            messages,
        } = self;
        let signal = event_loop.get_signal();
        let stop = signal.clone();
        event_loop
            .handle()
            .insert_source(shutdown, move |_, _, _| stop.stop())
            .map_err(|_| CompositorError::Unavailable)?;
        let mut drawn = Ok(());
        event_loop
            .run(None, &mut state, |state| {
                let handled = messages
                    .try_iter()
                    .try_for_each(|message| window.handle(message, state));
                if handled.is_err() {
                    drawn = handled;
                    signal.stop();
                }
            })
            .map_err(|_| CompositorError::Unavailable)?;
        drawn
    }
}

impl HostWindow {
    fn output_record(&self) -> Result<OutputRecord, CompositorError> {
        let (size, scale) = self.output;
        let pixels = |length: i32| u32::try_from(length).map_err(|_| CompositorError::Unavailable);
        Ok(OutputRecord::builder()
            .identifier(OutputIdentifier::new(0))
            .name(OUTPUT_NAME)
            .pixel_width(pixels(size.w)?)
            .pixel_height(pixels(size.h)?)
            .scale(scale)
            .build())
    }

    fn view(&self) -> HostView {
        HostView {
            window: self.backend.window_size(),
            output: self.output,
        }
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

    fn draw(&mut self, state: &mut HeadlessState) -> Result<(), CompositorError> {
        let size = self.backend.window_size();
        let scale = self.view().render_scale();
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
        let (damage, states) = self.paint((&mut tracker, age), &state.windows)?;
        self.tracked = Some((tracker, size));
        self.backend
            .submit(damage.as_deref())
            .map_err(|_| CompositorError::Unavailable)?;
        state.send_frame_feedback(&states);
        Ok(())
    }

    fn paint(
        &mut self,
        (tracker, age): (&mut OutputDamageTracker, usize),
        windows: &WindowRegistry,
    ) -> Result<Painted, CompositorError> {
        let view = self.view();
        let (bounds, scale) = (view.output_bounds(), view.render_scale());
        let (renderer, mut target) = self
            .backend
            .bind()
            .map_err(|_| CompositorError::Unavailable)?;
        let elements: Vec<_> = render_list(renderer, windows, scale)
            .into_iter()
            .filter_map(|element| CropRenderElement::from_element(element, scale, bounds))
            .collect();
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
    let output = (backend.window_size(), backend.scale_factor());
    let window = HostWindow::builder()
        .output(output)
        .backend(backend)
        .background(background)
        .build();
    Ok((window, host_events))
}

fn follow_host(
    event_loop: &EventLoop<'static, HeadlessState>,
    (host_events, mut view): HostSource,
    messages: Sender<HostMessage>,
) -> Result<(), CompositorError> {
    let stop = StopOnDrop(event_loop.get_signal());
    event_loop
        .handle()
        .insert_source(host_events, move |event, (), state| match event {
            WinitEvent::CloseRequested => stop.0.stop(),
            WinitEvent::Redraw => {
                let _ = messages.send(HostMessage::RedrawDue);
            }
            WinitEvent::Resized { size, .. } => {
                view = keep_pointer_on_host_pixel(state, view, size);
                let _ = messages.send(HostMessage::ContentChanged);
            }
            WinitEvent::Input(input) => forward(state, InputAction::from_backend(&input, view)),
            WinitEvent::Focus(false) => forward(state, Some(InputAction::ReleaseHeld)),
            WinitEvent::Focus(true) => {}
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(())
}

fn keep_pointer_on_host_pixel(
    state: &mut HeadlessState,
    view: HostView,
    size: Size<i32, Physical>,
) -> HostView {
    let resized = HostView {
        window: size,
        ..view
    };
    let moved = state
        .pointer_location
        .map(|location| location.upscale(view.render_scale()))
        .map(|host_pixel| resized.output_location(host_pixel))
        .map(|location| InputAction::motion_to(location.x, location.y));
    forward(state, moved);
    resized
}

fn forward(state: &mut HeadlessState, action: Option<InputAction>) {
    if let Some(action) = action {
        let _ = state.apply_input(action);
    }
}
