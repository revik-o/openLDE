use std::path::PathBuf;

use crate::scenario_error::ScenarioError;
use crate::step::Step;
use crate::step_fields::StepFields;

fn parse_swipe(fields: &StepFields) -> Result<Step, ScenarioError> {
    Ok(Step::TouchpadSwipe {
        fingers: fields.unsigned("fingers")?,
        delta_x: fields.number("delta_x")?,
        delta_y: fields.number_or("delta_y", 0.0)?,
        duration_milliseconds: fields.unsigned("duration_milliseconds")?,
        release: fields.flag_or("release", true)?,
    })
}

pub(crate) fn parse_step(fields: &StepFields) -> Result<Step, ScenarioError> {
    let action = fields.text("action")?;
    match action.as_str() {
        "launch" => Ok(Step::Launch {
            application: fields.text("application")?,
        }),
        "wait" => Ok(Step::Wait {
            duration_milliseconds: fields.unsigned("duration_milliseconds")?,
        }),
        "capture" => Ok(Step::Capture {
            name: fields.text("name")?,
            expect_reference: fields.optional_text("expect_reference")?.map(PathBuf::from),
        }),
        "signal" => Ok(Step::Signal {
            application: fields.text("application")?,
            signal: fields.text("signal")?,
        }),
        "expect" => Ok(Step::Expect {
            property: fields.text("property")?,
            equals: fields.expected("equals")?,
            within_milliseconds: fields.optional_unsigned("within_milliseconds")?,
        }),
        "type_text" => Ok(Step::TypeText {
            text: fields.text("text")?,
        }),
        "key" => Ok(Step::Key {
            chord: fields.text("chord")?,
        }),
        "touchpad_swipe" => parse_swipe(fields),
        _ => Err(ScenarioError::UnknownAction {
            line: fields.line(),
            action,
        }),
    }
}
