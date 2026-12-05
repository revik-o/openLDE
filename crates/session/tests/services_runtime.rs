use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::channel as synchronization_channel;
use std::time::{Duration, Instant};

use calloop::EventLoop;
use calloop::channel::{Event, Sender};
use openlde_session::ServicesRuntime;
use tokio::time::sleep as async_sleep;

fn runtime() -> ServicesRuntime {
    ServicesRuntime::builder()
        .worker_threads(2)
        .initial_backoff(Duration::from_millis(10))
        .maximum_backoff(Duration::from_millis(40))
        .build()
}

#[test]
fn panicking_task_is_restarted() {
    let (running, _receiver) = runtime().start::<()>().unwrap();
    let starts = Arc::new(AtomicUsize::new(0));
    let task_starts = Arc::clone(&starts);
    let (replacement_started, replacement_observed) = synchronization_channel();
    running.supervise("clock", move |_sender: Sender<()>| {
        let task_starts = Arc::clone(&task_starts);
        let replacement_started = replacement_started.clone();
        async move {
            let attempt = task_starts.fetch_add(1, Ordering::SeqCst);
            assert_ne!(attempt, 0, "first task attempt panics");
            let _ = replacement_started.send(());
        }
    });
    let replacement = replacement_observed.recv_timeout(Duration::from_secs(2));
    assert!(replacement.is_ok(), "replacement future did not start");
    assert!(
        running.restart_count("clock") >= 1,
        "panicking task was not restarted"
    );
    assert!(
        starts.load(Ordering::SeqCst) >= 2,
        "task factory was not invoked again"
    );
    running.shutdown(Duration::from_secs(1));
}

#[test]
fn message_from_task_reaches_event_loop() {
    let (running, receiver) = runtime().start::<u32>().unwrap();
    let mut event_loop = EventLoop::<Vec<u32>>::try_new().unwrap();
    event_loop
        .handle()
        .insert_source(receiver, |event, (), messages| {
            if let Event::Msg(message) = event {
                messages.push(message);
            }
        })
        .unwrap();
    running.supervise("message", |sender: Sender<u32>| async move {
        let _ = sender.send(42);
    });
    let mut messages = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(2);
    while messages.is_empty() && Instant::now() < deadline {
        event_loop
            .dispatch(Duration::from_millis(50), &mut messages)
            .unwrap();
    }
    assert_eq!(
        messages,
        vec![42],
        "service message did not reach the event loop"
    );
    running.shutdown(Duration::from_secs(1));
}

#[test]
fn event_loop_never_blocks_on_a_slow_task() {
    let (running, receiver) = runtime().start::<()>().unwrap();
    let mut event_loop = EventLoop::<()>::try_new().unwrap();
    event_loop
        .handle()
        .insert_source(receiver, |_, (), ()| {})
        .unwrap();
    let (started, observed) = synchronization_channel();
    let finished = Arc::new(AtomicBool::new(false));
    let task_finished = Arc::clone(&finished);
    let registration_started = Instant::now();
    running.supervise("slow", move |_sender: Sender<()>| {
        let started = started.clone();
        let task_finished = Arc::clone(&task_finished);
        async move {
            let _ = started.send(());
            async_sleep(Duration::from_secs(3)).await;
            task_finished.store(true, Ordering::SeqCst);
        }
    });
    let registration_elapsed = registration_started.elapsed();
    let task_started = observed.recv_timeout(Duration::from_secs(2)).is_ok();
    let before = Instant::now();
    event_loop
        .dispatch(Duration::from_millis(50), &mut ())
        .unwrap();
    let elapsed = before.elapsed();
    assert!(task_started, "slow service task did not start");
    assert!(
        registration_elapsed < Duration::from_millis(200),
        "service registration blocked for {registration_elapsed:?}"
    );
    assert!(
        !finished.load(Ordering::SeqCst),
        "slow service finished before dispatch returned"
    );
    assert!(
        elapsed < Duration::from_millis(200),
        "event loop dispatch blocked for {elapsed:?}"
    );
    running.shutdown(Duration::from_secs(1));
}
