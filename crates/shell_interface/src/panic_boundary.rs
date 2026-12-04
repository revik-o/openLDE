use std::any::Any;
use std::borrow::Cow;
use std::mem::forget;
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};

use tracing::error;

use crate::BoundaryOutcome;

const MAXIMUM_PAYLOAD_DROP_ATTEMPTS: u8 = 4;

pub struct PanicBoundary {
    widget_name: String,
    reset_count: u32,
}

impl PanicBoundary {
    pub fn new(widget_name: &str) -> Self {
        Self {
            widget_name: widget_name.to_owned(),
            reset_count: 0,
        }
    }

    pub fn run<Value>(
        &mut self,
        operation: impl FnOnce() -> Value + UnwindSafe,
    ) -> BoundaryOutcome<Value> {
        match catch_unwind(operation) {
            Ok(value) => BoundaryOutcome::Completed(value),
            Err(payload) => {
                self.reset_count = self.reset_count.saturating_add(1);
                let panic_message = extract_panic_message(payload.as_ref());
                discard_payload(payload);
                error!(
                    widget = %self.widget_name,
                    panic_message = %panic_message,
                    "shell widget panicked and was reset"
                );
                BoundaryOutcome::Reset
            }
        }
    }

    pub fn reset_count(&self) -> u32 {
        self.reset_count
    }
}

fn extract_panic_message(payload: &(dyn Any + Send)) -> Cow<'static, str> {
    if let Some(message) = payload.downcast_ref::<&'static str>() {
        return Cow::Borrowed(message);
    }
    if let Some(message) = payload.downcast_ref::<String>() {
        return Cow::Owned(message.clone());
    }
    Cow::Borrowed("non-string panic payload")
}

fn discard_payload(payload: Box<dyn Any + Send>) {
    let remaining_payload = (0..MAXIMUM_PAYLOAD_DROP_ATTEMPTS)
        .try_fold(payload, |current_payload, _| {
            catch_unwind(AssertUnwindSafe(|| drop(current_payload))).err()
        });
    if let Some(leaked_payload) = remaining_payload {
        forget(leaked_payload);
    }
}
