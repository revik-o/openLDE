use std::borrow::Cow;

use bon::Builder;
use toml::Spanned;
use toml::de::{DeTable, DeValue, Error as TomlError};

use crate::line_number::line_number;
use crate::setting_entry::SettingEntry;
use crate::{Configuration, ConfigurationProblem, LoadedConfiguration};

type TableItem<'table> = (
    &'table Spanned<Cow<'table, str>>,
    &'table Spanned<DeValue<'table>>,
);

#[derive(Builder)]
pub(crate) struct ConfigurationParser<'text> {
    text: &'text str,
    #[builder(default)]
    configuration: Configuration,
    #[builder(default)]
    problems: Vec<ConfigurationProblem>,
}

impl<'text> ConfigurationParser<'text> {
    pub(crate) fn parse(text: &'text str) -> LoadedConfiguration {
        let (document, errors) = DeTable::parse_recoverable(text);
        Self::builder()
            .text(text)
            .problems(
                errors
                    .iter()
                    .map(|error| syntax_problem(text, error))
                    .collect(),
            )
            .build()
            .read_root(document.get_ref())
    }

    fn read_root(mut self, root: &DeTable<'_>) -> LoadedConfiguration {
        root.iter().for_each(|item| self.read_root_item(item));
        LoadedConfiguration::new(self.configuration, self.problems)
    }

    fn entry<'item>(&self, section: &str, item: TableItem<'item>) -> SettingEntry<'item> {
        let (key, value) = item;
        let path = match section {
            "" => key.get_ref().to_string(),
            _ => format!("{section}.{}", key.get_ref()),
        };
        SettingEntry::builder()
            .path(path)
            .line(line_number(self.text, key.span().start))
            .value(value.get_ref())
            .build()
    }

    fn read_root_item(&mut self, item: TableItem<'_>) {
        let entry = self.entry("", item);
        if self.has_syntax_problem(entry.line()) {
            return;
        }
        match entry.table() {
            Some(table) => table
                .iter()
                .for_each(|child| self.read_setting(entry.path(), child)),
            None => self.problems.push(entry.invalid("expected a table")),
        }
    }

    fn read_setting(&mut self, section: &str, item: TableItem<'_>) {
        let entry = self.entry(section, item);
        if self.has_syntax_problem(entry.line()) {
            return;
        }
        if let Err(problem) = self.apply(&entry) {
            self.problems.push(problem);
        }
    }

    fn has_syntax_problem(&self, line: usize) -> bool {
        self.problems.iter().any(|problem| {
            matches!(problem, ConfigurationProblem::Syntax { line: found, .. } if *found == line)
        })
    }

    fn apply(&mut self, entry: &SettingEntry<'_>) -> Result<(), ConfigurationProblem> {
        let configuration = &mut self.configuration;
        match entry.path() {
            "keyboard.layout" => self.apply_layout(entry),
            "keyboard.variant" => entry
                .string()
                .map(|value| value.clone_into(&mut configuration.keyboard.variant)),
            "keyboard.options" => entry
                .string()
                .map(|value| value.clone_into(&mut configuration.keyboard.options)),
            "appearance.theme" => entry
                .theme()
                .map(|theme| configuration.appearance.theme = theme),
            "dock.auto_hide" => entry
                .boolean()
                .map(|value| configuration.dock.auto_hide = value),
            _ => Err(entry.unknown()),
        }
    }

    fn apply_layout(&mut self, entry: &SettingEntry<'_>) -> Result<(), ConfigurationProblem> {
        let layout = entry.string()?;
        if layout.is_empty() {
            return Err(entry.invalid("the layout must not be empty"));
        }
        layout.clone_into(&mut self.configuration.keyboard.layout);
        Ok(())
    }
}

fn syntax_problem(text: &str, error: &TomlError) -> ConfigurationProblem {
    ConfigurationProblem::Syntax {
        line: error.span().map_or(1, |span| line_number(text, span.start)),
        message: error.message().to_owned(),
    }
}
