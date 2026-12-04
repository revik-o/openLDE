use std::io::{Error, Result, Write};
use std::panic::{AssertUnwindSafe, catch_unwind, panic_any};
use std::sync::{Arc, Mutex};

use openlde_shell_interface::{BoundaryOutcome, PanicBoundary};
use tracing::subscriber::with_default;
use tracing_subscriber::fmt;

#[derive(Clone, Default)]
struct LogWriter(Arc<Mutex<Vec<u8>>>);

impl Write for LogWriter {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        let mut output = self
            .0
            .lock()
            .map_err(|_| Error::other("log buffer poisoned"))?;
        output.write(bytes)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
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
    let output = LogWriter::default();
    let captured = output.clone();
    let subscriber = fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || output.clone())
        .finish();
    with_default(subscriber, || {
        let mut boundary = PanicBoundary::new("dock");
        let _outcome = boundary.run(|| panic!("layout failed"));
    });
    let logs = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(
        logs.lines().any(|event| event.contains("ERROR")
            && event.contains("dock")
            && event.contains("layout failed")),
        "one error event must contain the widget name and panic message: {logs}"
    );
}
