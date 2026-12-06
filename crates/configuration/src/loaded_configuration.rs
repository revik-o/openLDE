use bon::Builder;

use crate::{Configuration, ConfigurationProblem};

#[derive(Builder, Clone, Debug, Eq, PartialEq)]
pub struct LoadedConfiguration {
    pub configuration: Configuration,
    pub problems: Vec<ConfigurationProblem>,
}
