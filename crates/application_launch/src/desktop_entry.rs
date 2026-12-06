use std::path::PathBuf;

use crate::{DesktopEntryError, ExecuteError, Locale};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesktopEntry;

impl DesktopEntry {
    pub fn parse(_text: &str, _identifier: &str) -> Result<Self, DesktopEntryError> {
        Ok(Self)
    }

    pub fn name(&self, _locale: &Locale) -> &str {
        Default::default()
    }

    pub fn generic_name(&self, _locale: &Locale) -> Option<&str> {
        None
    }

    pub fn comment(&self, _locale: &Locale) -> Option<&str> {
        None
    }

    pub fn icon(&self) -> Option<&str> {
        None
    }

    pub fn categories(&self) -> &[String] {
        &[]
    }

    pub fn keywords(&self, _locale: &Locale) -> Vec<&str> {
        Vec::new()
    }

    pub fn is_hidden(&self) -> bool {
        false
    }

    pub fn command_line(&self, _files: &[PathBuf]) -> Result<Vec<String>, ExecuteError> {
        Ok(Vec::new())
    }
}
