use std::time::Duration;

use bon::Builder;
use calloop::channel::{Channel, channel};
use tokio::runtime::Builder as TokioBuilder;

use crate::{RunningServices, ServicesRuntimeError};

type ServicesStart<Message> =
    Result<(RunningServices<Message>, Channel<Message>), ServicesRuntimeError>;

#[derive(Builder)]
pub struct ServicesRuntime {
    worker_threads: usize,
    initial_backoff: Duration,
    maximum_backoff: Duration,
    #[builder(default = Duration::from_secs(60))]
    stable_run: Duration,
}

impl ServicesRuntime {
    pub fn start<Message>(self) -> ServicesStart<Message> {
        let runtime = TokioBuilder::new_multi_thread()
            .worker_threads(self.worker_threads.max(1))
            .thread_name("openlde-services")
            .enable_all()
            .build()?;
        let (sender, receiver) = channel();
        let running = RunningServices::builder()
            .runtime(runtime)
            .sender(sender)
            .initial_backoff(self.initial_backoff)
            .maximum_backoff(self.maximum_backoff)
            .stable_run(self.stable_run)
            .build();
        Ok((running, receiver))
    }
}
