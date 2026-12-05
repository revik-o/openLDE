use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use bon::Builder;
use calloop::channel::Sender;
use tokio::runtime::Runtime;

use crate::supervisor::Supervisor;

#[derive(Builder)]
#[builder(start_fn(vis = "pub(crate)"))]
pub struct RunningServices<Message> {
    runtime: Option<Runtime>,
    sender: Sender<Message>,
    initial_backoff: Duration,
    maximum_backoff: Duration,
    stable_run: Duration,
    #[builder(skip)]
    restart_counts: Mutex<HashMap<String, Arc<AtomicU32>>>,
}

impl<Message> RunningServices<Message> {
    pub fn supervise<Task, TaskFuture>(&self, name: &str, task: Task)
    where
        Message: Send + 'static,
        Task: Fn(Sender<Message>) -> TaskFuture + Send + 'static,
        TaskFuture: Future<Output = ()> + Send + 'static,
    {
        let restarts = Arc::clone(self.counts().entry(name.to_owned()).or_default());
        let supervisor = Supervisor::builder()
            .name(name.to_owned())
            .task(Arc::new(Mutex::new(task)))
            .sender(self.sender.clone())
            .initial_backoff(self.initial_backoff)
            .maximum_backoff(self.maximum_backoff)
            .stable_run(self.stable_run)
            .restarts(restarts)
            .build();
        if let Some(runtime) = &self.runtime {
            runtime.spawn(supervisor.run());
        }
    }

    pub fn restart_count(&self, name: &str) -> u32 {
        self.counts()
            .get(name)
            .map_or(0, |restarts| restarts.load(Ordering::SeqCst))
    }

    pub fn shutdown(self, timeout: Duration) {
        let mut services = self;
        if let Some(runtime) = services.runtime.take() {
            runtime.shutdown_timeout(timeout);
        }
    }

    fn counts(&self) -> MutexGuard<'_, HashMap<String, Arc<AtomicU32>>> {
        self.restart_counts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl<Message> Drop for RunningServices<Message> {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}
