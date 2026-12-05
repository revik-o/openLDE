use std::backtrace::Backtrace;
use std::fs::{File, create_dir_all};
use std::io::{Error as IoError, Read, Seek, SeekFrom, Write};
use std::panic::{Location, PanicHookInfo, set_hook, take_hook};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, RwLock};
use std::thread::{Builder as ThreadBuilder, JoinHandle, current};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bon::Builder;

use crate::CrashReportError;

const LOG_TAIL_BYTES: u64 = 64 * 1024;
const LOG_TAIL_LINES: usize = 100;
const WRITER_THREAD_NAME: &str = "openlde-crash-report";
const SKIPPED_BACKTRACE: &str = "<not captured: an earlier backtrace was being resolved>";

#[derive(Builder)]
pub struct CrashReport {
    state_directory: PathBuf,
    log_file_path: Option<PathBuf>,
}

#[derive(Builder)]
struct CapturedPanic {
    time: Duration,
    message: String,
    location: String,
    thread_name: String,
    backtrace: Option<Backtrace>,
}

#[derive(Builder)]
struct ReportWriter {
    symbol_resolution: Arc<RwLock<()>>,
    panics: Option<Sender<CapturedPanic>>,
    thread: Option<JoinHandle<()>>,
}

impl CrashReport {
    pub fn install_panic_hook(self) {
        let writer = match ReportWriter::start(self) {
            Ok(writer) => writer,
            Err(error) => {
                eprintln!("failed to start the crash report writer: {error}");
                return;
            }
        };
        let previous_hook = take_hook();
        set_hook(Box::new(move |panic_hook_information| {
            let capturing = writer.symbol_resolution.try_read();
            let backtrace = capturing.is_ok().then(Backtrace::force_capture);
            writer.queue(CapturedPanic::capture(panic_hook_information, backtrace));
            if capturing.is_ok() {
                previous_hook(panic_hook_information);
            }
        }));
    }

    pub fn write_for(
        &self,
        panic_hook_information: &PanicHookInfo<'_>,
    ) -> Result<PathBuf, CrashReportError> {
        let backtrace = Some(Backtrace::force_capture());
        let panic = CapturedPanic::capture(panic_hook_information, backtrace);
        self.write(&panic, &panic.resolve_backtrace())
    }

    fn write(&self, panic: &CapturedPanic, backtrace: &str) -> Result<PathBuf, CrashReportError> {
        let contents = self.contents(panic, backtrace);
        let directory = self.state_directory.join("crashes");
        create_dir_all(&directory)?;
        let path = directory.join(format!(
            "crash-{}.{:09}.txt",
            panic.time.as_secs(),
            panic.time.subsec_nanos()
        ));
        File::create_new(&path)?.write_all(contents.as_bytes())?;
        Ok(path)
    }

    fn contents(&self, panic: &CapturedPanic, backtrace: &str) -> String {
        let CapturedPanic {
            message,
            location,
            thread_name,
            ..
        } = panic;
        let log_lines = self.last_log_lines();
        format!(
            "message: {message}\nlocation: {location}\nthread: {thread_name}\n\
             backtrace:\n{backtrace}\nlast log lines:\n{log_lines}\n"
        )
    }

    fn last_log_lines(&self) -> String {
        self.log_file_path
            .as_deref()
            .and_then(|path| read_tail(path).ok())
            .map(|tail| last_lines(&String::from_utf8_lossy(&tail)))
            .unwrap_or_default()
    }
}

impl CapturedPanic {
    fn capture(panic_hook_information: &PanicHookInfo<'_>, backtrace: Option<Backtrace>) -> Self {
        let message = panic_hook_information
            .payload_as_str()
            .unwrap_or("<not text>");
        let location = panic_hook_information
            .location()
            .map(Location::to_string)
            .unwrap_or_default();
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Self::builder()
            .time(time)
            .message(message.to_owned())
            .location(location)
            .thread_name(current().name().unwrap_or("<unnamed>").to_owned())
            .maybe_backtrace(backtrace)
            .build()
    }

    fn resolve_backtrace(&self) -> String {
        self.backtrace
            .as_ref()
            .map_or_else(|| SKIPPED_BACKTRACE.to_owned(), ToString::to_string)
    }
}

impl ReportWriter {
    fn start(report: CrashReport) -> Result<Self, IoError> {
        let (panics, captured) = channel::<CapturedPanic>();
        let symbol_resolution = Arc::new(RwLock::new(()));
        let writer_resolution = Arc::clone(&symbol_resolution);
        let thread = ThreadBuilder::new()
            .name(WRITER_THREAD_NAME.to_owned())
            .spawn(move || {
                captured.iter().for_each(|panic| {
                    let resolving = writer_resolution.write();
                    let backtrace = panic.resolve_backtrace();
                    drop(resolving);
                    drop(report.write(&panic, &backtrace));
                });
            })?;
        Ok(Self::builder()
            .symbol_resolution(symbol_resolution)
            .panics(panics)
            .thread(thread)
            .build())
    }

    fn queue(&self, panic: CapturedPanic) {
        if let Some(panics) = &self.panics {
            drop(panics.send(panic));
        }
    }
}

impl Drop for ReportWriter {
    fn drop(&mut self) {
        drop(self.panics.take());
        if let Some(thread) = self.thread.take() {
            drop(thread.join());
        }
    }
}

fn read_tail(path: &Path) -> Result<Vec<u8>, IoError> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(LOG_TAIL_BYTES)))?;
    let mut tail = Vec::new();
    file.take(LOG_TAIL_BYTES).read_to_end(&mut tail)?;
    Ok(tail)
}

fn last_lines(text: &str) -> String {
    let skipped = text.lines().count().saturating_sub(LOG_TAIL_LINES);
    text.lines().skip(skipped).collect::<Vec<_>>().join("\n")
}
