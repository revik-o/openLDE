use std::sync::mpsc::channel as result_channel;
use std::thread::spawn;
use std::time::Duration;

use smithay::reexports::calloop::channel::channel;

use super::CompositorThread;
use crate::CompositorError;

#[test]
fn run_until_returns_the_error_of_a_compositor_thread_that_ended_by_itself() {
    let (stop_request, _stop_requests) = channel();
    let (ended_sender, ended) = channel::<()>();
    let thread = spawn(move || {
        drop(ended_sender);
        Err(CompositorError::Unavailable)
    });
    let compositor_thread = CompositorThread::builder()
        .stop_request(stop_request)
        .thread(thread)
        .ended(ended)
        .build();
    let (_shutdown_sender, shutdown) = channel::<()>();
    let (result_sender, result) = result_channel();
    spawn(move || {
        let _ = result_sender.send(compositor_thread.run_until(shutdown));
    });
    let returned = result.recv_timeout(Duration::from_secs(5));
    assert!(
        matches!(returned, Ok(Err(CompositorError::Unavailable))),
        "run_until must return the ended thread's error without a shutdown, got {returned:?}"
    );
}
