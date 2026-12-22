use crate::scenario_error::ScenarioError;
use crate::step::Step;
use crate::step_fields::{StepFields, StepTable};
use crate::step_parser::parse_step;

pub(crate) fn parse_steps(tables: Vec<StepTable>, text: &str) -> Result<Vec<Step>, ScenarioError> {
    tables
        .into_iter()
        .try_fold((false, Vec::new()), |(fingers_held, mut steps), table| {
            let fields = StepFields::from_table(table, text);
            let step = parse_step(&fields)?;
            let held_after = match &step {
                Step::TouchpadSwipe { .. } if fingers_held => {
                    return Err(ScenarioError::SwipeWhileFingersHeld {
                        line: fields.line(),
                    });
                }
                Step::TouchpadSwipe { release, .. } => !release,
                _ => fingers_held,
            };
            steps.push(step);
            Ok((held_after, steps))
        })
        .map(|(_, steps)| steps)
}
