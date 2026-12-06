use std::path::{Path, PathBuf};

use bon::Builder;

use crate::{AppearanceSettings, DockSettings, KeyboardLayout, LoadedConfiguration};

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
    pub fn from_toml(_text: &str) -> LoadedConfiguration {
        unchanged_defaults()
    }

    pub fn load(_path: &Path) -> LoadedConfiguration {
        unchanged_defaults()
    }

    pub fn default_path() -> Option<PathBuf> {
        None
    }
}

fn unchanged_defaults() -> LoadedConfiguration {
    LoadedConfiguration::builder()
        .configuration(Configuration::default())
        .problems(Vec::new())
        .build()
}
