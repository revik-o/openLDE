use std::fmt::Debug;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::sleep;
use std::time::Duration;

use log::{Level, Log, Record};
use openlde_session::LogBridge;
use tracing::field::{Field, Visit};
use tracing::subscriber::with_default;
use tracing::{Event, Level as EventLevel, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::{Layer, Registry};

const TARGET: &str = "wayland_backend";
const BROKEN_PIPE: &str = "Io error: Broken pipe (os error 32)";
const CONNECTION_RESET: &str = "Io error: Connection reset by peer (os error 104)";
const LONG_WINDOW: Duration = Duration::from_secs(600);
const SHORT_WINDOW: Duration = Duration::from_secs(1);
const PAUSE_PAST_SHORT_WINDOW: Duration = Duration::from_millis(1200);

type Forwarded = (EventLevel, String);

#[derive(Clone, Default)]
struct CapturedEvents(Arc<Mutex<Vec<Forwarded>>>);

#[derive(Default)]
struct MessageText(String);

impl Visit for MessageText {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            value.clone_into(&mut self.0);
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl<Collector: Subscriber> Layer<Collector> for CapturedEvents {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, Collector>) {
        let mut message = MessageText::default();
        event.record(&mut message);
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((*event.metadata().level(), message.0));
    }
}

fn bridge_with_window(window: Duration) -> LogBridge {
    LogBridge::builder()
        .repeats_per_window(5)
        .window(window)
        .build()
}

fn report_error(bridge: &LogBridge, message: &str) {
    bridge.log(
        &Record::builder()
            .level(Level::Error)
            .target(TARGET)
            .args(format_args!("{message}"))
            .build(),
    );
}

fn events_during(action: impl FnOnce()) -> Vec<Forwarded> {
    let captured = CapturedEvents::default();
    with_default(Registry::default().with(captured.clone()), action);
    let events = captured.0.lock().unwrap_or_else(PoisonError::into_inner);
    events.clone()
}

fn count_of(events: &[Forwarded], message: &str) -> usize {
    let expected = (EventLevel::ERROR, message.to_owned());
    events.iter().filter(|event| **event == expected).count()
}

#[test]
fn a_burst_of_identical_records_is_cut_to_the_limit() {
    let bridge = bridge_with_window(LONG_WINDOW);

    let events = events_during(|| (0..1000).for_each(|_| report_error(&bridge, BROKEN_PIPE)));

    assert_eq!(
        events.len(),
        5,
        "1000 identical records in one window must reach the subscriber 5 times"
    );
    assert_eq!(
        count_of(&events, BROKEN_PIPE),
        5,
        "every forwarded event must keep the record's level and message, got {events:?}"
    );
}

#[test]
fn different_records_are_limited_separately() {
    let bridge = bridge_with_window(LONG_WINDOW);

    let events = events_during(|| {
        (0..20).for_each(|_| {
            report_error(&bridge, BROKEN_PIPE);
            report_error(&bridge, CONNECTION_RESET);
        });
    });

    assert_eq!(
        (
            count_of(&events, BROKEN_PIPE),
            count_of(&events, CONNECTION_RESET),
            events.len()
        ),
        (5, 5, 10),
        "each of two interleaved messages must reach the subscriber 5 times, got {events:?}"
    );
}

#[test]
fn dropped_repeats_are_summarised_once_the_window_ends() {
    let bridge = bridge_with_window(SHORT_WINDOW);
    let burst = events_during(|| (0..20).for_each(|_| report_error(&bridge, BROKEN_PIPE)));
    sleep(PAUSE_PAST_SHORT_WINDOW);

    let later = events_during(|| {
        report_error(&bridge, BROKEN_PIPE);
        report_error(&bridge, BROKEN_PIPE);
    });

    let repeated = (EventLevel::ERROR, BROKEN_PIPE.to_owned());
    let summary = (
        EventLevel::WARN,
        format!("15 repeats of the previous {TARGET} record were dropped"),
    );
    assert_eq!(
        (burst.len(), later),
        (5, vec![summary, repeated.clone(), repeated]),
        "the first record after the window must be preceded by one summary of the 15 dropped"
    );
}
