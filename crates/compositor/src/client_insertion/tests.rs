use std::fmt::Debug;
use std::io::Error as InputOutputError;
use std::sync::{Arc, Mutex};

use smithay::reexports::calloop::PostAction;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber, subscriber::with_default};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::{Layer, Registry};

use super::{accept_inserted_client, report_client_insertion};

#[derive(Default)]
struct WarningFields(Vec<String>);

impl Visit for WarningFields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() != "message" {
            self.0.push(format!("{value:?}"));
        }
    }
}

struct WarningRecorder(Arc<Mutex<WarningFields>>);

impl<Subscribed: Subscriber> Layer<Subscribed> for WarningRecorder {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, Subscribed>) {
        if *event.metadata().level() != Level::WARN {
            return;
        }
        if let Ok(mut fields) = self.0.lock() {
            event.record(&mut *fields);
        }
    }
}

fn record_warnings<Output>(action: impl FnOnce() -> Output) -> (Output, Vec<String>) {
    let warnings = Arc::new(Mutex::new(WarningFields::default()));
    let subscriber = Registry::default().with(WarningRecorder(Arc::clone(&warnings)));
    let output = with_default(subscriber, action);
    let fields = warnings
        .lock()
        .map(|recorded| recorded.0.clone())
        .unwrap_or_default();
    (output, fields)
}

fn carry_the_insertion_error(fields: &[String]) -> bool {
    fields
        .iter()
        .any(|field| field.contains("no room for another client"))
}

#[test]
fn a_failed_client_insertion_is_logged_as_a_warning_with_the_error() {
    let ((), fields) = record_warnings(|| {
        report_client_insertion(Err(InputOutputError::other("no room for another client")));
    });
    assert!(
        carry_the_insertion_error(&fields),
        "a failed client insertion must be a warning with the error as a field, got {fields:?}"
    );
}

#[test]
fn a_failed_client_insertion_is_logged_and_the_listener_keeps_accepting() {
    let (post_action, fields) = record_warnings(|| {
        accept_inserted_client(Err(InputOutputError::other("no room for another client")))
    });
    assert!(
        carry_the_insertion_error(&fields),
        "the listener step must warn with the insertion error as a field, got {fields:?}"
    );
    assert_eq!(
        post_action,
        PostAction::Continue,
        "the listener must keep accepting after a failed insertion"
    );
}
