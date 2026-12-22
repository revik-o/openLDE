use std::path::PathBuf;

use crate::scenario_error::ScenarioError;
use crate::step::Step;
use crate::step_fields::StepFields;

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
        }),
        _ => Err(ScenarioError::UnknownAction {
            line: fields.line(),
            action,
        }),
    }
}
