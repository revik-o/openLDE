use std::fs::{OpenOptions, create_dir_all};
use std::io::stderr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use bon::Builder;
use tracing_appender::non_blocking;
use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_subscriber::fmt::layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{Layer, Registry};

use crate::{LevelFilter, LoggingError, LoggingSubscriber};

#[derive(Builder)]
pub struct Logging {
    state_directory: PathBuf,
    level_filter: LevelFilter,
    #[builder(skip)]
    writers: Mutex<Option<SessionWriters>>,
    #[builder(skip)]
    log_file_path: OnceLock<PathBuf>,
}

struct SessionWriters {
    standard_error: (NonBlocking, WorkerGuard),
    file: (NonBlocking, WorkerGuard),
}

impl Logging {
    pub fn subscriber(&self) -> Result<LoggingSubscriber, LoggingError> {
        let (standard_error, file) = self.writer_handles()?;
        let filter = self.level_filter.tracing_level();
        let stderr_layer = layer().with_writer(standard_error).with_filter(filter);
        let file_layer = layer()
            .with_ansi(false)
            .with_writer(file)
            .with_filter(filter);
        Ok(Box::new(
            Registry::default().with(stderr_layer).with(file_layer),
        ))
    }

    pub fn log_file_path(&self) -> &Path {
        self.log_file_path.get_or_init(|| self.make_log_file_path())
    }

    fn writer_handles(&self) -> Result<(NonBlocking, NonBlocking), LoggingError> {
        let mut writers = self.writers.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(writers) = writers.as_ref() {
            return Ok(writers.handles());
        }
        let created = SessionWriters::new(self.log_file_path())?;
        let handles = created.handles();
        *writers = Some(created);
        Ok(handles)
    }

    fn make_log_file_path(&self) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let seconds = timestamp.as_secs();
        let nanoseconds = timestamp.subsec_nanos();
        self.state_directory
            .join("openlde")
            .join("logs")
            .join(format!("session-{seconds}.{nanoseconds:09}.log"))
    }
}

impl SessionWriters {
    fn new(file_path: &Path) -> Result<Self, LoggingError> {
        if let Some(parent) = file_path.parent() {
            create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(file_path)?;
        Ok(Self {
            standard_error: non_blocking(stderr()),
            file: non_blocking(file),
        })
    }

    fn handles(&self) -> (NonBlocking, NonBlocking) {
        (self.standard_error.0.clone(), self.file.0.clone())
    }
}
