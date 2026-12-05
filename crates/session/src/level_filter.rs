use std::env::var;

use tracing_subscriber::filter::LevelFilter as TracingLevelFilter;

pub struct LevelFilter(TracingLevelFilter);

impl LevelFilter {
    pub fn from_environment(name: &str) -> Self {
        Self::from_text(&var(name).unwrap_or_default())
    }

    pub fn from_text(text: &str) -> Self {
        let level = Some(text)
            .filter(|text| !text.is_empty())
            .and_then(|text| text.parse().ok())
            .unwrap_or(TracingLevelFilter::INFO);
        Self(level)
    }

    pub(crate) fn tracing_level(&self) -> TracingLevelFilter {
        self.0
    }
}
