use std::sync::mpsc::{Receiver, Sender, channel};

use bon::Builder;
use openlde_configuration::KeyboardLayout;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::reexports::calloop::{EventLoop, EventSource};
use smithay::reexports::wayland_server::ListeningSocket;

use crate::CompositorError;
use crate::compositor::serve_clients;
use crate::compositor_state::HeadlessState;
use crate::offscreen_output::OffscreenOutput;
use crate::parked_backend::ParkedBackend;
use crate::shortcut_actions::{FrameObserver, TerminalLauncher};

pub(crate) type ServedLoop = EventLoop<'static, HeadlessState>;
pub(crate) type Callbacks = (Option<TerminalLauncher>, Option<FrameObserver>);
pub(crate) type BackendInputs<'layout> = (OffscreenOutput, &'layout KeyboardLayout, Callbacks);
pub(crate) type BackendStart<Handler> =
    for<'layout> fn(
        ListeningSocket,
        BackendInputs<'layout>,
    ) -> Result<BackendLoop<Handler>, CompositorError>;

pub(crate) trait MessageHandler: Sized + 'static {
    type Message: 'static;

    const CONTENT_CHANGED: Self::Message;

    fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool;

    fn handle(
        &mut self,
        message: Self::Message,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError>;
}

#[derive(Builder)]
pub(crate) struct BackendLoop<Handler: MessageHandler> {
    event_loop: ServedLoop,
    state: HeadlessState,
    handler: Handler,
    messages: Receiver<Handler::Message>,
    wake: Sender<Handler::Message>,
}

impl<Handler: MessageHandler> BackendLoop<Handler> {
    pub(crate) fn serve<Open>(
        socket: ListeningSocket,
        (offscreen, keyboard_layout, (open_terminal, frame_observer)): BackendInputs<'_>,
        open: Open,
    ) -> Result<Self, CompositorError>
    where
        Open: FnOnce(
            &ServedLoop,
            &mut HeadlessState,
            Sender<Handler::Message>,
        ) -> Result<Handler, CompositorError>,
    {
        let (sender, messages) = channel();
        let dispatched = sender.clone();
        let wake = sender.clone();
        let (event_loop, mut state, _display) = serve_clients(socket, offscreen, move || {
            let _ = dispatched.send(Handler::CONTENT_CHANGED);
        })?;
        state.add_keyboard(keyboard_layout)?;
        state.open_terminal = open_terminal;
        state.frame_observer = frame_observer;
        let handler = open(&event_loop, &mut state, sender)?;
        Ok(Self::builder()
            .event_loop(event_loop)
            .state(state)
            .handler(handler)
            .messages(messages)
            .wake(wake)
            .build())
    }

    pub(crate) fn park(self) -> ParkedBackend {
        ParkedBackend::park(self)
    }

    pub(crate) fn unpark() -> Result<Self, CompositorError> {
        ParkedBackend::unpark()
    }

    pub(crate) fn run_until<Shutdown>(self, shutdown: Shutdown) -> Result<(), CompositorError>
    where
        Shutdown: EventSource<Ret = ()> + 'static,
    {
        let Self {
            mut event_loop,
            mut state,
            mut handler,
            messages,
            wake,
        } = self;
        let loop_handle = event_loop.handle();
        let signal = event_loop.get_signal();
        let stop = signal.clone();
        event_loop
            .handle()
            .insert_source(shutdown, move |_, _, _| stop.stop())
            .map_err(|_| CompositorError::Unavailable)?;
        let mut outcome = Ok(());
        event_loop
            .run(None, &mut state, |state| {
                state.advance_cursor_clock();
                state.answer_dmabuf_imports(|dmabuf| handler.import_dmabuf(dmabuf));
                let handled = messages
                    .try_iter()
                    .try_for_each(|message| handler.handle(message, state));
                let wake = wake.clone();
                state.schedule_cursor_frame(&loop_handle, move || {
                    let _ = wake.send(Handler::CONTENT_CHANGED);
                });
                if handled.is_err() {
                    outcome = handled;
                    signal.stop();
                }
            })
            .map_err(|_| CompositorError::Unavailable)?;
        outcome
    }
}
