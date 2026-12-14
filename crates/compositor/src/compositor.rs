use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::iter::from_fn;
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::Builder as ThreadBuilder;

use bon::Builder;
use openlde_configuration::KeyboardLayout;
use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::reexports::calloop::channel::{
    Channel, Event, Sender as LoopSender, channel as loop_channel,
};
use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::{EventLoop, Interest, LoopHandle, LoopSignal, Mode, PostAction};
use smithay::reexports::wayland_server::{Display, DisplayHandle, ListeningSocket};

use crate::backend_loop::{BackendStart, MessageHandler};
use crate::client_insertion::accept_inserted_client;
use crate::compositor_state::{CompositorRequest, HeadlessClient, HeadlessState};
use crate::compositor_thread::CompositorThread;
use crate::drm_backend::DrmBackend;
use crate::nested_backend::NestedBackend;
use crate::offscreen_output::OffscreenOutput;
use crate::parked_backend::ParkedBackend;
use crate::running_compositor::CompositorLoop;
use crate::shortcut_actions::TerminalLauncher;
use crate::title_bars::TitleBars;
use crate::{CompositorError, HeadlessOutput, RunningCompositor};

type ThreadChannels = (Sender<LoopSender<()>>, Channel<CompositorRequest>);
type Devices = (
    OffscreenOutput,
    Vec<OutputRecord>,
    KeyboardLayout,
    Option<TerminalLauncher>,
);
type SharedDisplay = Arc<Mutex<Display<HeadlessState>>>;
type Served = (
    EventLoop<'static, HeadlessState>,
    HeadlessState,
    SharedDisplay,
);

#[derive(Builder)]
pub struct Compositor {
    outputs: Option<Vec<OutputRecord>>,
    runtime_directory: PathBuf,
    #[builder(into)]
    socket_name: String,
    headless_output: Option<HeadlessOutput>,
    #[builder(default = [0, 0, 0, 255])]
    background_colour: [u8; 4],
    #[builder(default)]
    keyboard_layout: KeyboardLayout,
    open_terminal: Option<TerminalLauncher>,
}

impl Compositor {
    pub fn start_headless(self) -> Result<RunningCompositor, CompositorError> {
        let outputs = self
            .outputs
            .unwrap_or_else(|| vec![default_output(self.headless_output)]);
        let offscreen = OffscreenOutput::builder()
            .maybe_output(self.headless_output)
            .background_colour(self.background_colour)
            .build();
        let devices = (offscreen, outputs, self.keyboard_layout, self.open_terminal);
        let (socket_path, socket) = bind_socket(self.runtime_directory.join(self.socket_name))?;
        let (sender, receiver) = channel();
        let (request_sender, request_receiver) = loop_channel();
        let (ended_sender, ended) = loop_channel::<()>();
        let thread = ThreadBuilder::new()
            .name("openlde-compositor".into())
            .spawn(move || {
                let outcome = run(socket, devices, (sender, request_receiver));
                drop(ended_sender);
                outcome
            })
            .map_err(|_| CompositorError::Unavailable)?;
        let stop_request = receiver.recv().map_err(|_| CompositorError::Unavailable)?;
        let compositor_thread = CompositorThread::builder()
            .stop_request(stop_request)
            .thread(thread)
            .ended(ended)
            .build();
        Ok(RunningCompositor::builder()
            .socket_path(socket_path)
            .requests(request_sender)
            .compositor_loop(CompositorLoop::Thread(compositor_thread))
            .build())
    }

    pub fn start_nested(self) -> Result<RunningCompositor, CompositorError> {
        self.start_parked(NestedBackend::start, CompositorLoop::Nested)
    }

    pub fn start_drm(self) -> Result<RunningCompositor, CompositorError> {
        self.start_parked(DrmBackend::start, CompositorLoop::Drm)
    }

    fn start_parked<Handler: MessageHandler>(
        self,
        start: BackendStart<Handler>,
        parked: fn(ParkedBackend) -> CompositorLoop,
    ) -> Result<RunningCompositor, CompositorError> {
        let offscreen = OffscreenOutput::builder()
            .background_colour(self.background_colour)
            .build();
        let (socket_path, socket) = bind_socket(self.runtime_directory.join(self.socket_name))?;
        let inputs = (offscreen, &self.keyboard_layout, self.open_terminal);
        let backend = start(socket, inputs)?;
        let compositor_loop = parked(backend.park());
        let (request_sender, _) = loop_channel();
        Ok(RunningCompositor::builder()
            .socket_path(socket_path)
            .requests(request_sender)
            .compositor_loop(compositor_loop)
            .build())
    }
}

fn bind_socket(socket_path: PathBuf) -> Result<(PathBuf, ListeningSocket), CompositorError> {
    let socket = ListeningSocket::bind_absolute(socket_path.clone())
        .map_err(|_| CompositorError::Unavailable)?;
    Ok((socket_path, socket))
}

fn default_output(headless_output: Option<HeadlessOutput>) -> OutputRecord {
    let screen = headless_output.unwrap_or_else(|| {
        HeadlessOutput::builder()
            .width(1920)
            .height(1080)
            .scale(1.0)
            .build()
    });
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(0))
        .name("HEADLESS-1")
        .pixel_width(screen.width)
        .pixel_height(screen.height)
        .scale(screen.scale)
        .build()
}

fn run(
    socket: ListeningSocket,
    (offscreen, outputs, keyboard_layout, open_terminal): Devices,
    (ready, requests): ThreadChannels,
) -> Result<(), CompositorError> {
    let (mut event_loop, mut state, display) = serve_clients(socket, offscreen, || {})?;
    state.advertise_offscreen_dmabuf()?;
    state.add_keyboard(&keyboard_layout)?;
    state.open_terminal = open_terminal;
    outputs
        .into_iter()
        .try_for_each(|record| state.connect_output(record))?;
    let loop_handle = event_loop.handle();
    request_channel(&loop_handle, requests, display.clone())?;
    ready
        .send(stop_channel(&loop_handle, event_loop.get_signal())?)
        .map_err(|_| CompositorError::Unavailable)?;
    event_loop
        .run(None, &mut state, |state| {
            state.answer_dmabuf_imports(|_| false);
            state.schedule_retries(&loop_handle);
        })
        .map_err(|_| CompositorError::Unavailable)?;
    let failure = state.failure.take();
    let clients = state.disconnect_clients();
    with_display(&display, |display| {
        clients.into_iter().for_each(|client| {
            let _ = display.backend().dispatch_single_client(&mut state, client);
        });
        Ok(())
    })
    .map_err(|_| CompositorError::Unavailable)?;
    failure.map_or(Ok(()), Err)
}

pub(crate) fn serve_clients(
    socket: ListeningSocket,
    offscreen: OffscreenOutput,
    after_dispatch: impl Fn() + Clone + 'static,
) -> Result<Served, CompositorError> {
    let display = Display::<HeadlessState>::new().map_err(|_| CompositorError::Unavailable)?;
    let event_loop = EventLoop::try_new().map_err(|_| CompositorError::Unavailable)?;
    let loop_handle = event_loop.handle();
    let title_bars = title_bar_channel(&loop_handle, after_dispatch.clone())?;
    let mut state = HeadlessState::new(&display.handle(), offscreen, title_bars);
    state.loop_signal = Some(event_loop.get_signal());
    client_listener(&loop_handle, socket, display.handle())?;
    let descriptor = display
        .as_fd()
        .try_clone_to_owned()
        .map_err(|_| CompositorError::Unavailable)?;
    let shared = Arc::new(Mutex::new(display));
    let served = shared.clone();
    loop_handle
        .insert_source(
            Generic::new(descriptor, Interest::READ, Mode::Level),
            move |_, _, state| {
                serve_pending_clients(&served, state)?;
                after_dispatch();
                Ok(PostAction::Continue)
            },
        )
        .map_err(|_| CompositorError::Unavailable)?;
    Ok((event_loop, state, shared))
}

fn title_bar_channel(
    loop_handle: &LoopHandle<HeadlessState>,
    after_painting: impl Fn() + 'static,
) -> Result<TitleBars, CompositorError> {
    let (sender, receiver) = loop_channel();
    loop_handle
        .insert_source(receiver, move |event, (), state| {
            if let Event::Msg(painted) = event {
                state.refresh_title_bars(Some(painted));
                after_painting();
            }
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(TitleBars::start(sender))
}

fn serve_pending_clients(
    display: &SharedDisplay,
    state: &mut HeadlessState,
) -> InputOutputResult<()> {
    with_display(display, |display| display.dispatch_clients(state))?;
    state.popups.cleanup();
    state.follow_ended_popup_grab();
    state.refresh_title_bars(None);
    state.send_due_initial_configures();
    state.refresh_pointer_focus();
    state.refresh_selection_offers();
    state.refresh_surface_outputs();
    with_display(display, Display::flush_clients)
}

fn with_display<Output>(
    display: &SharedDisplay,
    action: impl FnOnce(&mut Display<HeadlessState>) -> InputOutputResult<Output>,
) -> InputOutputResult<Output> {
    let mut guard = display
        .lock()
        .map_err(|_| InputOutputError::other("display lock poisoned"))?;
    action(&mut guard)
}

fn client_listener(
    loop_handle: &LoopHandle<HeadlessState>,
    socket: ListeningSocket,
    mut display: DisplayHandle,
) -> Result<(), CompositorError> {
    loop_handle
        .insert_source(
            Generic::new(socket, Interest::READ, Mode::Level),
            move |_, socket, _state| -> InputOutputResult<PostAction> {
                let mut streams = from_fn(|| socket.accept().transpose());
                streams.try_fold(PostAction::Continue, |_, stream| {
                    let data = Arc::new(HeadlessClient::default());
                    Ok(accept_inserted_client(display.insert_client(stream?, data)))
                })
            },
        )
        .map_or(Err(CompositorError::Unavailable), |_| Ok(()))
}

fn stop_channel(
    loop_handle: &LoopHandle<HeadlessState>,
    signal: LoopSignal,
) -> Result<LoopSender<()>, CompositorError> {
    let (sender, receiver) = loop_channel();
    loop_handle
        .insert_source(receiver, move |event, (), _state| match event {
            Event::Msg(()) | Event::Closed => signal.stop(),
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(sender)
}

fn request_channel(
    loop_handle: &LoopHandle<HeadlessState>,
    receiver: Channel<CompositorRequest>,
    display: SharedDisplay,
) -> Result<(), CompositorError> {
    loop_handle
        .insert_source(receiver, move |event, (), state| {
            if let Event::Msg(request) = event {
                let _ = serve_pending_clients(&display, state);
                state.answer(request);
            }
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(())
}
