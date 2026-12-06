use bon::Builder;

use crate::{Configuration, ConfigurationProblem};

#[derive(Builder, Clone, Debug, Eq, PartialEq)]
pub struct LoadedConfiguration {
    pub configuration: Configuration,
    pub problems: Vec<ConfigurationProblem>,
}

impl LoadedConfiguration {
    pub(crate) fn new(configuration: Configuration, problems: Vec<ConfigurationProblem>) -> Self {
        Self {
            configuration,
            problems,
        }
    }
}
