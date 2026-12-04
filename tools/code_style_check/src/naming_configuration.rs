use std::collections::BTreeMap;
use std::fs::read_to_string;
use std::path::Path;

use serde::Deserialize;
use toml::from_str;

pub const NAMING_CONFIGURATION_PATH: &str = "tools/code_style_check/naming.toml";

#[derive(Deserialize, Default)]
pub struct NamingConfiguration {
    denied_words: BTreeMap<String, String>,
}

impl NamingConfiguration {
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join(NAMING_CONFIGURATION_PATH);
        let text = read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        from_str(text).map_err(|error| format!("invalid {NAMING_CONFIGURATION_PATH}: {error}"))
    }

    pub fn replacement_for(&self, word: &str) -> Option<&str> {
        self.denied_words.get(word).map(String::as_str)
    }
}
