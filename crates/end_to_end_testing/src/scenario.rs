use bon::Builder;
use toml::from_str;

use crate::output_size::OutputSize;
use crate::raw_scenario::RawScenario;
use crate::scenario_error::ScenarioError;
use crate::step::Step;
use crate::step_sequence::parse_steps;

#[derive(Builder, Clone, Debug, Default, PartialEq)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub theme: String,
    pub output: OutputSize,
    pub steps: Vec<Step>,
}

impl Scenario {
    pub fn from_toml(text: &str) -> Result<Self, ScenarioError> {
        let raw: RawScenario =
            from_str(text).map_err(|error| ScenarioError::Syntax(error.to_string()))?;
        let steps = parse_steps(raw.steps, text)?;
        let output = OutputSize::builder()
            .width(raw.output.width)
            .height(raw.output.height)
            .scale(raw.output.scale)
            .build();
        Ok(Self::builder()
            .name(raw.name)
            .description(raw.description)
            .theme(raw.theme)
            .output(output)
            .steps(steps)
            .build())
    }
}
