use std::env::var;

use bon::Builder;

const ENVIRONMENT_VARIABLES: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

#[derive(Builder, Clone, Debug, Default, PartialEq, Eq)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct Locale {
    #[builder(into)]
    language: String,
    #[builder(into)]
    country: String,
    #[builder(into)]
    modifier: String,
}

impl Locale {
    pub fn parse(text: &str) -> Self {
        let (without_modifier, modifier) = text.split_once('@').unwrap_or((text, ""));
        let (without_encoding, _) = without_modifier
            .split_once('.')
            .unwrap_or((without_modifier, ""));
        let (language, country) = without_encoding
            .split_once('_')
            .unwrap_or((without_encoding, ""));
        Self::builder()
            .language(language)
            .country(country)
            .modifier(modifier)
            .build()
    }

    pub fn from_environment() -> Self {
        ENVIRONMENT_VARIABLES
            .iter()
            .filter_map(|name| var(name).ok())
            .find(|value| !value.is_empty())
            .map_or_else(Self::default, |value| Self::parse(&value))
    }

    pub(crate) fn candidates(&self) -> Vec<String> {
        let language = &self.language;
        let country = &self.country;
        let modifier = &self.modifier;
        [
            (!country.is_empty() && !modifier.is_empty())
                .then(|| format!("{language}_{country}@{modifier}")),
            (!country.is_empty()).then(|| format!("{language}_{country}")),
            (!modifier.is_empty()).then(|| format!("{language}@{modifier}")),
            Some(language.clone()),
        ]
        .into_iter()
        .flatten()
        .filter(|_| !language.is_empty())
        .collect()
    }
}
