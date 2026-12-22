use bon::Builder;
use serde::Deserialize;

use crate::step_fields::StepTable;

#[derive(Builder, Deserialize)]
pub(crate) struct RawOutput {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

#[derive(Builder, Deserialize)]
pub(crate) struct RawScenario {
    pub name: String,
    pub description: String,
    pub theme: String,
    pub output: RawOutput,
    #[serde(default, rename = "step")]
    pub steps: Vec<StepTable>,
}
