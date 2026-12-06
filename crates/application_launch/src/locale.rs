#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Locale;

impl Locale {
    pub fn parse(_text: &str) -> Self {
        Self
    }

    pub fn from_environment() -> Self {
        Self
    }
}
