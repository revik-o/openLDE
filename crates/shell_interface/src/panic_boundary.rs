use std::any::Any;
use std::borrow::Cow;
use std::mem::forget;
use std::panic::{UnwindSafe, catch_unwind};

use tracing::error;

use crate::BoundaryOutcome;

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
                let panic_message = consume_panic_message(payload);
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

fn consume_panic_message(payload: Box<dyn Any + Send>) -> Cow<'static, str> {
    let payload = match payload.downcast::<String>() {
        Ok(message) => return Cow::Owned(*message),
        Err(payload) => payload,
    };
    match payload.downcast::<&'static str>() {
        Ok(message) => Cow::Borrowed(*message),
        Err(payload) => {
            forget(payload);
            Cow::Borrowed("non-string panic payload")
        }
    }
}
