use std::collections::BTreeMap;

use bon::Builder;
use serde::{Deserialize, Serialize};
use toml::{from_str, to_string};

use crate::expected_value::ExpectedValue;

pub(crate) const RESULTS_FILE: &str = "results.toml";
pub(crate) const PARTIAL_RESULTS_FILE: &str = "results.toml.partial";

#[derive(Builder, Debug, Deserialize, Serialize)]
pub(crate) struct GuestReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) failure: Option<String>,
    #[serde(default)]
    #[builder(default)]
    pub(crate) completed_steps: usize,
    #[serde(default)]
    #[builder(default)]
    observations: BTreeMap<String, ExpectedValue>,
}

impl GuestReport {
    pub(crate) fn record(&mut self, step_index: usize, value: ExpectedValue) {
        self.observations.insert(step_index.to_string(), value);
    }

    pub(crate) fn observation(&self, step_index: usize) -> Option<&ExpectedValue> {
        self.observations.get(&step_index.to_string())
    }

    pub(crate) fn to_toml(&self) -> Result<String, String> {
        to_string(self).map_err(|error| error.to_string())
    }

    pub(crate) fn from_toml(text: &str) -> Result<Self, String> {
        from_str(text).map_err(|error| error.to_string())
    }
}
