use std::panic::panic_any;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::channel as synchronization_channel;
use std::thread::sleep as blocking_sleep;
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
fn long_panicking_poll_counts_toward_the_backoff_reset() {
    let initial_backoff = Duration::from_secs(1);
    let (running, _receiver) = ServicesRuntime::builder()
        .worker_threads(2)
        .initial_backoff(initial_backoff)
        .maximum_backoff(Duration::from_secs(2))
        .stable_run(Duration::from_millis(200))
        .build()
        .start::<()>()
        .unwrap();
    let attempts = AtomicUsize::new(0);
    let (timestamp_sender, timestamps) = synchronization_channel();
    running.supervise("backoff reset", move |_sender: Sender<()>| {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst);
        let timestamp_sender = timestamp_sender.clone();
        async move {
            match attempt {
                0 => panic!("first poll increases the backoff"),
                1 => {
                    blocking_sleep(Duration::from_millis(210));
                    let _ = timestamp_sender.send(Instant::now());
                    panic!("long poll should reset the backoff");
                }
                _ => {
                    let _ = timestamp_sender.send(Instant::now());
                }
            }
        }
    });
    let panicked_at = timestamps.recv_timeout(Duration::from_secs(5)).unwrap();
    let restarted_at = timestamps.recv_timeout(Duration::from_secs(5)).unwrap();
    running.shutdown(Duration::from_secs(1));
    let retry_delay = restarted_at.duration_since(panicked_at);
    assert!(
        (initial_backoff..Duration::from_millis(1750)).contains(&retry_delay),
        "expected the initial {initial_backoff:?} backoff after a long panicking poll, but retry took {retry_delay:?}"
    );
}

#[test]
fn nested_panic_payloads_are_released() {
    struct PanickingPayload(Arc<()>);

    impl Drop for PanickingPayload {
        fn drop(&mut self) {
            panic_any(Arc::clone(&self.0));
        }
    }

    let (running, _receiver) = runtime().start::<()>().unwrap();
    let payload = Arc::new(());
    let task_payload = Arc::clone(&payload);
    let has_panicked = AtomicBool::new(false);
    let (restarted, restart_observed) = synchronization_channel();
    running.supervise("nested panic", move |_sender: Sender<()>| {
        let should_panic = !has_panicked.swap(true, Ordering::SeqCst);
        let task_payload = Arc::clone(&task_payload);
        let restarted = restarted.clone();
        async move {
            if should_panic {
                panic_any(PanickingPayload(task_payload));
            }
            let _ = restarted.send(());
        }
    });
    let restart = restart_observed.recv_timeout(Duration::from_secs(2));
    running.shutdown(Duration::from_secs(1));
    assert!(
        restart.is_ok(),
        "service did not restart after the nested panic"
    );
    assert_eq!(
        Arc::strong_count(&payload),
        1,
        "nested panic payload retained a strong reference after shutdown"
    );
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
