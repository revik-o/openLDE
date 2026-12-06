use std::path::PathBuf;

use bon::Builder;

use crate::execute_tokenizer::Token;
use crate::file_uri::file_uri;

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub(crate) struct FieldCodes {
    files: Vec<PathBuf>,
    name: String,
    icon: Option<String>,
    identifier: String,
}

impl FieldCodes {
    pub(crate) fn expand(&self, tokens: &[Token]) -> Vec<String> {
        tokens
            .iter()
            .flat_map(|token| self.expand_token(token))
            .collect()
    }

    fn expand_token(&self, token: &Token) -> Vec<String> {
        match token.text.as_str() {
            "%F" => self.paths(),
            "%U" => self.uris(),
            "%i" => self
                .icon
                .as_deref()
                .map(|icon| vec!["--icon".to_owned(), icon.to_owned()])
                .unwrap_or_default(),
            text => Some(self.expand_text(text))
                .filter(|expanded| token.quoted || !expanded.is_empty())
                .into_iter()
                .collect(),
        }
    }

    fn paths(&self) -> Vec<String> {
        self.files
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect()
    }

    fn uris(&self) -> Vec<String> {
        self.files.iter().map(|path| file_uri(path)).collect()
    }

    fn expand_text(&self, text: &str) -> String {
        let mut result = String::new();
        let mut after_percent = false;
        for character in text.chars() {
            if after_percent {
                result.push_str(&self.code_value(character));
                after_percent = false;
            } else if character == '%' {
                after_percent = true;
            } else {
                result.push(character);
            }
        }
        result
    }

    fn code_value(&self, code: char) -> String {
        let first = self.files.first();
        match code {
            '%' => "%".to_owned(),
            'f' => first
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            'u' => first.map(|path| file_uri(path)).unwrap_or_default(),
            'c' => self.name.clone(),
            'k' => self.identifier.clone(),
            _ => String::new(),
        }
    }
}
