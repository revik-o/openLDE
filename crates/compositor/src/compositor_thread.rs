use std::thread::JoinHandle;

use bon::Builder;
use smithay::reexports::calloop::channel::{Channel, Sender};
use smithay::reexports::calloop::{EventLoop, EventSource, LoopSignal};

use crate::CompositorError;

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub(crate) struct CompositorThread {
    stop_request: Sender<()>,
    thread: JoinHandle<Result<(), CompositorError>>,
    ended: Channel<()>,
}

impl CompositorThread {
    pub(crate) fn run_until<Shutdown>(self, shutdown: Shutdown) -> Result<(), CompositorError>
    where
        Shutdown: EventSource<Ret = ()> + 'static,
    {
        let Self {
            stop_request,
            thread,
            ended,
        } = self;
        let waited = wait_for_first(shutdown, ended);
        let stopped = stop_and_join(&stop_request, thread);
        stopped.and(waited)
    }

    pub(crate) fn stop(self) -> Result<(), CompositorError> {
        stop_and_join(&self.stop_request, self.thread)
    }
}

fn stop_and_join(
    stop_request: &Sender<()>,
    thread: JoinHandle<Result<(), CompositorError>>,
) -> Result<(), CompositorError> {
    let _ = stop_request.send(());
    thread.join().map_err(|_| CompositorError::Unavailable)?
}

fn wait_for_first<Shutdown>(shutdown: Shutdown, ended: Channel<()>) -> Result<(), CompositorError>
where
    Shutdown: EventSource<Ret = ()> + 'static,
{
    let mut event_loop: EventLoop<'_, LoopSignal> =
        EventLoop::try_new().map_err(|_| CompositorError::Unavailable)?;
    let handle = event_loop.handle();
    handle
        .insert_source(shutdown, |_, _, signal| signal.stop())
        .map_err(|_| CompositorError::Unavailable)?;
    handle
        .insert_source(ended, |_, (), signal| signal.stop())
        .map_err(|_| CompositorError::Unavailable)?;
    let mut signal = event_loop.get_signal();
    event_loop
        .run(None, &mut signal, |_| {})
        .map_err(|_| CompositorError::Unavailable)
}

#[cfg(test)]
mod tests;
