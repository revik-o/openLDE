use crate::input_script_error::InputScriptError;
use crate::key_script::{chord_events, text_events};
use crate::step::Step;
use crate::swipe_script::SwipePlan;
use crate::timed_input_event::TimedInputEvent;

const MICROSECONDS_PER_MILLISECOND: u64 = 1000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputScript {
    pub events: Vec<TimedInputEvent>,
}

impl InputScript {
    pub fn from_step(step: &Step) -> Result<Self, InputScriptError> {
        let events = match step {
            Step::TypeText { text } => text_events(text)?,
            Step::Key { chord } => chord_events(chord)?,
            Step::TouchpadSwipe {
                fingers,
                delta_x,
                delta_y,
                duration_milliseconds,
                release,
            } => SwipePlan::builder()
                .fingers(*fingers)
                .delta_x(*delta_x)
                .delta_y(*delta_y)
                .duration_microseconds(
                    duration_milliseconds.saturating_mul(MICROSECONDS_PER_MILLISECOND),
                )
                .release(*release)
                .build()
                .events()?,
            _ => Vec::new(),
        };
        Ok(Self { events })
    }
}
