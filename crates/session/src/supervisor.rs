use std::any::Any;
use std::future::{Future, poll_fn};
use std::mem::forget;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use bon::Builder;
use calloop::channel::Sender;
use tokio::spawn;
use tokio::task::JoinError;
use tokio::time::sleep;
use tracing::error;

const STABLE_RUN: Duration = Duration::from_secs(60);

#[derive(Builder)]
pub(crate) struct Supervisor<Task, Message> {
    name: String,
    task: Arc<Mutex<Task>>,
    sender: Sender<Message>,
    initial_backoff: Duration,
    maximum_backoff: Duration,
    restarts: Arc<AtomicU32>,
}

struct PollTimer {
    started: Instant,
    elapsed: Arc<Mutex<Duration>>,
}

impl Drop for PollTimer {
    fn drop(&mut self) {
        *self.elapsed.lock().unwrap_or_else(PoisonError::into_inner) = self.started.elapsed();
    }
}

impl<Task, Message: Send + 'static> Supervisor<Task, Message> {
    pub(crate) async fn run<TaskFuture>(self)
    where
        Task: Fn(Sender<Message>) -> TaskFuture + Send + 'static,
        TaskFuture: Future<Output = ()> + Send + 'static,
    {
        let mut backoff = self.initial_backoff;
        let mut restarts = None;
        loop {
            let run_time = Arc::new(Mutex::new(Duration::ZERO));
            let attempt = self.attempt(restarts.take(), Arc::clone(&run_time));
            let Err(failure) = spawn(attempt).await else {
                return;
            };
            if !contain_panic(failure) {
                return;
            }
            let ran = *run_time.lock().unwrap_or_else(PoisonError::into_inner);
            let delay = self.delay_after(backoff, ran);
            self.report_panic(delay);
            sleep(delay).await;
            backoff = delay.saturating_mul(2);
            restarts = Some(Arc::clone(&self.restarts));
        }
    }

    fn attempt<TaskFuture>(
        &self,
        restarts: Option<Arc<AtomicU32>>,
        run_time: Arc<Mutex<Duration>>,
    ) -> impl Future<Output = ()> + Send + 'static
    where
        Task: Fn(Sender<Message>) -> TaskFuture + Send + 'static,
        TaskFuture: Future<Output = ()> + Send + 'static,
    {
        let task = Arc::clone(&self.task);
        let sender = self.sender.clone();
        async move {
            let started = Instant::now();
            if let Some(restarts) = restarts {
                restarts.fetch_add(1, Ordering::SeqCst);
            }
            let future = (task.lock().unwrap_or_else(PoisonError::into_inner))(sender);
            let mut future = pin!(future);
            poll_fn(|context| {
                let _timer = PollTimer {
                    started,
                    elapsed: Arc::clone(&run_time),
                };
                future.as_mut().poll(context)
            })
            .await;
        }
    }

    fn delay_after(&self, backoff: Duration, run_time: Duration) -> Duration {
        let delay = if run_time >= STABLE_RUN {
            self.initial_backoff
        } else {
            backoff
        };
        delay.min(self.maximum_backoff)
    }

    fn report_panic(&self, delay: Duration) {
        error!(task = %self.name, ?delay, "service task panicked, restarting");
    }
}

fn contain_panic(failure: JoinError) -> bool {
    let Ok(payload) = failure.try_into_panic() else {
        return false;
    };
    release(payload);
    true
}

fn release(payload: Box<dyn Any + Send>) {
    let Err(destructor_panic) = catch_unwind(AssertUnwindSafe(move || drop(payload))) else {
        return;
    };
    if let Err(repeated_panic) = catch_unwind(AssertUnwindSafe(move || drop(destructor_panic))) {
        forget(repeated_panic);
    }
}
