#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Flag {
    #[default]
    Disabled,
    Enabled,
}

impl From<bool> for Flag {
    fn from(enabled: bool) -> Self {
        if enabled {
            Flag::Enabled
        } else {
            Flag::Disabled
        }
    }
}

impl Flag {
    pub(crate) fn is_on(self) -> bool {
        self == Flag::Enabled
    }
}
