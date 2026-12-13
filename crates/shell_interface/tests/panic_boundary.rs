use std::env::{temp_dir, var_os};
use std::fmt::Debug;
use std::io::Result;
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any};
use std::process::Output;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use openlde_end_to_end_testing::TestBinaryRun;
use openlde_shell_interface::{BoundaryOutcome, PanicBoundary};
use tracing::field::{Field, Visit};
use tracing::subscriber::with_default;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::{Layer, Registry};

#[derive(Default)]
struct PanicFields {
    widget: String,
    panic_message: String,
}

impl Visit for PanicFields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        match field.name() {
            "widget" => self.widget = format!("{value:?}"),
            "panic_message" => self.panic_message = format!("{value:?}"),
            _ => {}
        }
    }
}

struct CaptureExpectedError(Arc<AtomicBool>);

impl<SubscriberType: Subscriber> Layer<SubscriberType> for CaptureExpectedError {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, SubscriberType>) {
        if *event.metadata().level() == Level::ERROR {
            let mut fields = PanicFields::default();
            event.record(&mut fields);
            if fields.widget == "dock" && fields.panic_message == "layout failed" {
                self.0.store(true, Ordering::Relaxed);
            }
        }
    }
}

#[test]
fn panic_payload_whose_destructor_panics_still_returns_reset() {
    struct PanickingPayload;

    impl Drop for PanickingPayload {
        fn drop(&mut self) {
            panic!("payload destructor failed");
        }
    }

    let mut boundary = PanicBoundary::new("dock");
    let result = catch_unwind(AssertUnwindSafe(|| {
        boundary.run(|| panic_any(PanickingPayload))
    }));
    assert!(
        matches!(result, Ok(BoundaryOutcome::Reset)),
        "a panic in the payload destructor must still return Reset"
    );
}

#[test]
fn panic_inside_boundary_returns_reset_state() {
    let mut boundary = PanicBoundary::new("dock");
    let outcome = boundary.run(|| -> u32 { panic!("layout failed") });
    assert!(
        matches!(outcome, BoundaryOutcome::Reset),
        "a panicking widget must return Reset"
    );
    assert_eq!(
        boundary.reset_count(),
        1,
        "a panic must increment the widget reset count"
    );
    assert_eq!(
        outcome.unwrap_or_reset(42),
        42,
        "Reset must use the fallback value"
    );
}

#[test]
fn panic_is_logged_with_widget_name() {
    const CHILD_MARKER: &str = "OPENLDE_TEST_PANIC_LOG_CHILD";
    if var_os(CHILD_MARKER).is_none() {
        let output = run_test_child("panic_is_logged_with_widget_name", CHILD_MARKER).unwrap();
        assert!(
            output.status.success(),
            "the isolated log assertion failed: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        return;
    }

    let captured = Arc::new(AtomicBool::new(false));
    let subscriber = Registry::default().with(CaptureExpectedError(Arc::clone(&captured)));
    with_default(subscriber, || {
        let mut boundary = PanicBoundary::new("dock");
        let _outcome = boundary.run(|| panic!("layout failed"));
    });
    assert!(
        captured.load(Ordering::Relaxed),
        "one ERROR event must carry both the widget name and panic message"
    );
}

#[test]
fn nested_panicking_payload_destructor_still_returns_reset() {
    const CHILD_MARKER: &str = "OPENLDE_TEST_PANIC_PAYLOAD_CHILD";

    struct PanickingField;

    impl Drop for PanickingField {
        fn drop(&mut self) {
            panic!("payload field destructor failed");
        }
    }

    struct PanickingPayload {
        _inner: PanickingField,
    }

    impl Drop for PanickingPayload {
        fn drop(&mut self) {
            panic!("payload destructor failed");
        }
    }

    if var_os(CHILD_MARKER).is_some() {
        let mut boundary = PanicBoundary::new("dock");
        let outcome = boundary.run(|| {
            panic_any(PanickingPayload {
                _inner: PanickingField,
            })
        });
        assert!(matches!(outcome, BoundaryOutcome::Reset));
        return;
    }

    let output = run_test_child(
        "nested_panicking_payload_destructor_still_returns_reset",
        CHILD_MARKER,
    )
    .unwrap();
    assert!(
        output.status.success(),
        "recovering from the nested payload must exit successfully: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_test_child(test: &str, child_marker: &str) -> Result<Output> {
    let output = TestBinaryRun::builder()
        .test_name(test)
        .marker_variable(child_marker)
        .include_ignored(true)
        .working_directory(temp_dir())
        .build()
        .run()?;
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed;"),
        "the child must run and pass exactly one test: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    Ok(output)
}
