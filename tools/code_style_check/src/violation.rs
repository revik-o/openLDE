use std::fmt::{Display, Formatter, Result as FormatResult};
use std::path::{Path, PathBuf};

use bon::Builder;

#[derive(Builder, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    #[builder(into)]
    path: PathBuf,
    line: usize,
    rule: &'static str,
    #[builder(into)]
    message: String,
}

impl Violation {
    pub fn at_file_start(path: &Path, rule: &'static str, message: String) -> Self {
        Self::builder()
            .path(path)
            .line(1)
            .rule(rule)
            .message(message)
            .build()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn rule(&self) -> &'static str {
        self.rule
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for Violation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
        write!(
            formatter,
            "{}:{}: [{}] {}",
            self.path.display(),
            self.line,
            self.rule,
            self.message
        )
    }
}
