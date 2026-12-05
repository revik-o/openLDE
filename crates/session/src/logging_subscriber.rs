use tracing::Subscriber;

pub type LoggingSubscriber = Box<dyn Subscriber + Send + Sync>;
