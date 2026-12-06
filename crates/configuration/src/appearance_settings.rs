use crate::ThemeChoice;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AppearanceSettings {
    pub theme: ThemeChoice,
}
