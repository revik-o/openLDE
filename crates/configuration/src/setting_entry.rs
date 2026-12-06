use bon::Builder;
use toml::de::{DeTable, DeValue};

use crate::{ConfigurationProblem, ThemeChoice};

#[derive(Builder)]
pub(crate) struct SettingEntry<'value> {
    path: String,
    line: usize,
    value: &'value DeValue<'value>,
}

impl<'value> SettingEntry<'value> {
    pub(crate) fn theme(&self) -> Result<ThemeChoice, ConfigurationProblem> {
        match self.string()? {
            "light" => Ok(ThemeChoice::Light),
            "dark" => Ok(ThemeChoice::Dark),
            _ => Err(self.invalid("expected \"light\" or \"dark\"")),
        }
    }

    pub(crate) fn line(&self) -> usize {
        self.line
    }

    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    pub(crate) fn table(&self) -> Option<&DeTable<'value>> {
        self.value.as_table()
    }

    pub(crate) fn string(&self) -> Result<&str, ConfigurationProblem> {
        self.expected(self.value.as_str(), "expected a string")
    }

    pub(crate) fn boolean(&self) -> Result<bool, ConfigurationProblem> {
        self.expected(self.value.as_bool(), "expected true or false")
    }

    fn expected<Found>(
        &self,
        found: Option<Found>,
        message: &str,
    ) -> Result<Found, ConfigurationProblem> {
        found.ok_or_else(|| self.invalid(message))
    }

    pub(crate) fn invalid(&self, message: &str) -> ConfigurationProblem {
        ConfigurationProblem::InvalidValue {
            line: self.line,
            key: self.path.clone(),
            message: message.to_owned(),
        }
    }

    pub(crate) fn unknown(&self) -> ConfigurationProblem {
        ConfigurationProblem::UnknownKey {
            line: self.line,
            key: self.path.clone(),
        }
    }
}
