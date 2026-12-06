use std::collections::HashMap;
use std::path::PathBuf;

use bon::Builder;

use crate::entry_group::desktop_entry_pairs;
use crate::execute_tokenizer::tokenize;
use crate::field_codes::FieldCodes;
use crate::localized_lookup::localized_lookup;
use crate::value_text::{split_list, unescape};
use crate::{DesktopEntryError, ExecuteError, Locale};

const LIST_KEYS: [&str; 2] = ["Categories", "Keywords"];

#[derive(Builder, Clone, Debug, PartialEq, Eq)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct DesktopEntry {
    identifier: String,
    values: HashMap<String, String>,
    lists: HashMap<String, Vec<String>>,
}

impl DesktopEntry {
    pub fn parse(text: &str, identifier: &str) -> Result<Self, DesktopEntryError> {
        let pairs = desktop_entry_pairs(text).ok_or(DesktopEntryError::MissingDesktopEntryGroup)?;
        let (list_pairs, value_pairs): (Vec<_>, Vec<_>) = pairs
            .into_iter()
            .partition(|(key, _)| LIST_KEYS.contains(&key.split('[').next().unwrap_or_default()));
        Ok(Self::builder()
            .identifier(identifier.to_owned())
            .values(
                value_pairs
                    .into_iter()
                    .map(|(key, value)| (key, unescape(&value)))
                    .collect(),
            )
            .lists(
                list_pairs
                    .into_iter()
                    .map(|(key, value)| (key, split_list(&value)))
                    .collect(),
            )
            .build())
    }

    pub fn name(&self, locale: &Locale) -> &str {
        self.localized_value("Name", locale).unwrap_or_default()
    }

    pub fn generic_name(&self, locale: &Locale) -> Option<&str> {
        self.localized_value("GenericName", locale)
    }

    pub fn comment(&self, locale: &Locale) -> Option<&str> {
        self.localized_value("Comment", locale)
    }

    pub fn icon(&self) -> Option<&str> {
        self.value("Icon").filter(|icon| !icon.is_empty())
    }

    pub fn categories(&self) -> &[String] {
        self.lists.get("Categories").map_or(&[], Vec::as_slice)
    }

    pub fn keywords(&self, locale: &Locale) -> Vec<&str> {
        localized_lookup(&self.lists, "Keywords", locale)
            .map(|words| words.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    pub fn is_hidden(&self) -> bool {
        self.is_true("Hidden")
            || self.is_true("NoDisplay")
            || self.value("Type") != Some("Application")
    }

    pub fn command_line(&self, files: &[PathBuf]) -> Result<Vec<String>, ExecuteError> {
        let execute = self.value("Exec").ok_or(ExecuteError::MissingExecute)?;
        let tokens = tokenize(execute)?;
        let words = FieldCodes::builder()
            .files(files.to_vec())
            .name(self.value("Name").unwrap_or_default().to_owned())
            .maybe_icon(self.icon().map(ToOwned::to_owned))
            .identifier(self.identifier.clone())
            .build()
            .expand(&tokens);
        Some(words)
            .filter(|words| !words.is_empty())
            .ok_or(ExecuteError::MissingExecute)
    }

    fn value(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    fn is_true(&self, key: &str) -> bool {
        self.value(key) == Some("true")
    }

    fn localized_value(&self, key: &str, locale: &Locale) -> Option<&str> {
        localized_lookup(&self.values, key, locale).map(String::as_str)
    }
}
