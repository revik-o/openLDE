use std::os::fd::AsFd;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::Builder as ThreadBuilder;

use bon::Builder;
use smithay::reexports::calloop::channel::{
    Channel, Event, Sender as LoopSender, channel as loop_channel,
};
use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::{EventLoop, Interest, LoopHandle, LoopSignal, Mode, PostAction};
use smithay::reexports::wayland_server::{Display, ListeningSocket};

use crate::compositor_state::{HeadlessClient, HeadlessState};
use crate::{CompositorError, RunningCompositor, SurfaceSnapshot};

#[derive(Builder)]
pub struct Compositor {
    runtime_directory: PathBuf,
    #[builder(into)]
    socket_name: String,
}

impl Compositor {
    pub fn start_headless(self) -> Result<RunningCompositor, CompositorError> {
        let socket_path = self.runtime_directory.join(self.socket_name);
        let socket = ListeningSocket::bind_absolute(socket_path.clone())
            .map_err(|_| CompositorError::Unavailable)?;
        let (sender, receiver) = channel();
        let (snapshot_sender, snapshot_receiver) = loop_channel();
        let thread = ThreadBuilder::new()
            .name("openlde-compositor".into())
            .spawn(move || run(socket, &sender, snapshot_receiver))
            .map_err(|_| CompositorError::Unavailable)?;
        let signal = receiver.recv().map_err(|_| CompositorError::Unavailable)?;
        Ok(RunningCompositor::builder()
            .socket_path(socket_path)
            .signal(signal)
            .snapshots(snapshot_sender)
            .thread(thread)
            .build())
    }
}

fn run(
    socket: ListeningSocket,
    sender: &Sender<LoopSender<()>>,
    snapshot_receiver: Channel<Sender<Vec<SurfaceSnapshot>>>,
) -> Result<(), CompositorError> {
    let mut display = Display::<HeadlessState>::new().map_err(|_| CompositorError::Unavailable)?;
    let mut state = HeadlessState::new(&display.handle());
    let mut event_loop = EventLoop::try_new().map_err(|_| CompositorError::Unavailable)?;
    let loop_handle = event_loop.handle();
    let mut display_handle = display.handle();
    snapshot_channel(&loop_handle, snapshot_receiver)?;
    loop_handle
        .insert_source(
            Generic::new(socket, Interest::READ, Mode::Level),
            move |_, socket, _state| {
                while let Some(stream) = socket.accept()? {
                    let _ =
                        display_handle.insert_client(stream, Arc::new(HeadlessClient::default()));
                }
                Ok(PostAction::Continue)
            },
        )
        .map_err(|_| CompositorError::Unavailable)?;
    let descriptor = display
        .as_fd()
        .try_clone_to_owned()
        .map_err(|_| CompositorError::Unavailable)?;
    loop_handle
        .insert_source(
            Generic::new(descriptor, Interest::READ, Mode::Level),
            move |_, _, state| {
                display.dispatch_clients(state)?;
                display.flush_clients()?;
                Ok(PostAction::Continue)
            },
        )
        .map_err(|_| CompositorError::Unavailable)?;
    sender
        .send(stop_channel(&loop_handle, event_loop.get_signal())?)
        .map_err(|_| CompositorError::Unavailable)?;
    event_loop
        .run(None, &mut state, |_| {})
        .map_err(|_| CompositorError::Unavailable)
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

fn snapshot_channel(
    loop_handle: &LoopHandle<HeadlessState>,
    receiver: Channel<Sender<Vec<SurfaceSnapshot>>>,
) -> Result<(), CompositorError> {
    loop_handle
        .insert_source(receiver, |event, (), state| {
            if let Event::Msg(sender) = event {
                let _ = sender.send(state.surface_snapshots());
            }
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(())
}
