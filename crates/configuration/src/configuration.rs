use std::fs::read_to_string;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use bon::Builder;

use crate::configuration_location::default_configuration_path;
use crate::configuration_parser::ConfigurationParser;
use crate::{
    AppearanceSettings, ConfigurationProblem, DockSettings, KeyboardLayout, LoadedConfiguration,
};

#[derive(Builder, Clone, Debug, Default, Eq, PartialEq)]
pub struct Configuration {
    #[builder(default)]
    pub keyboard: KeyboardLayout,
    #[builder(default)]
    pub appearance: AppearanceSettings,
    #[builder(default)]
    pub dock: DockSettings,
}

impl Configuration {
    pub fn from_toml(text: &str) -> LoadedConfiguration {
        ConfigurationParser::parse(text)
    }

    pub fn load(path: &Path) -> LoadedConfiguration {
        match read_to_string(path) {
            Ok(text) => Self::from_toml(&text),
            Err(error) if error.kind() == ErrorKind::NotFound => with_problems(Vec::new()),
            Err(error) => with_problems(vec![ConfigurationProblem::Unreadable {
                message: error.to_string(),
            }]),
        }
    }

    pub fn default_path() -> Option<PathBuf> {
        default_configuration_path()
    }
}

fn with_problems(problems: Vec<ConfigurationProblem>) -> LoadedConfiguration {
    LoadedConfiguration::builder()
        .configuration(Configuration::default())
        .problems(problems)
        .build()
}
