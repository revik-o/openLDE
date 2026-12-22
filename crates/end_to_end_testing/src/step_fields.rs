use std::collections::BTreeMap;

use bon::Builder;
use toml::{Spanned, Value};

use crate::expected_value::ExpectedValue;
use crate::line_numbers::line_of;
use crate::scenario_error::ScenarioError;

pub(crate) type StepTable = Spanned<BTreeMap<String, Spanned<Value>>>;

#[derive(Builder)]
pub(crate) struct StepFields<'text> {
    fields: BTreeMap<String, Spanned<Value>>,
    text: &'text str,
    line: usize,
}

impl<'text> StepFields<'text> {
    pub(crate) fn from_table(table: StepTable, text: &'text str) -> Self {
        let table_line = line_of(text, table.span().start);
        let fields = table.into_inner();
        let line = fields
            .get("action")
            .map_or(table_line, |action| line_of(text, action.span().start));
        Self::builder().fields(fields).text(text).line(line).build()
    }

    pub(crate) fn line(&self) -> usize {
        self.line
    }

    fn field(&self, name: &str) -> Result<&Spanned<Value>, ScenarioError> {
        self.fields
            .get(name)
            .ok_or_else(|| ScenarioError::MissingField {
                line: self.line,
                field: name.to_owned(),
            })
    }

    fn wrong_type(&self, name: &str, field: &Spanned<Value>) -> ScenarioError {
        ScenarioError::WrongType {
            line: line_of(self.text, field.span().start),
            field: name.to_owned(),
        }
    }

    pub(crate) fn text(&self, name: &str) -> Result<String, ScenarioError> {
        let field = self.field(name)?;
        field
            .get_ref()
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| self.wrong_type(name, field))
    }

    pub(crate) fn optional_text(&self, name: &str) -> Result<Option<String>, ScenarioError> {
        self.fields
            .contains_key(name)
            .then(|| self.text(name))
            .transpose()
    }

    pub(crate) fn unsigned(&self, name: &str) -> Result<u64, ScenarioError> {
        let field = self.field(name)?;
        field
            .get_ref()
            .as_integer()
            .and_then(|number| u64::try_from(number).ok())
            .ok_or_else(|| self.wrong_type(name, field))
    }

    pub(crate) fn expected(&self, name: &str) -> Result<ExpectedValue, ScenarioError> {
        let field = self.field(name)?;
        match field.get_ref() {
            Value::String(text) => Ok(ExpectedValue::Text(text.clone())),
            Value::Integer(number) => Ok(ExpectedValue::Integer(*number)),
            Value::Float(number) => Ok(ExpectedValue::Float(*number)),
            Value::Boolean(flag) => Ok(ExpectedValue::Boolean(*flag)),
            _ => Err(self.wrong_type(name, field)),
        }
    }
}
