#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointerVisibility {
    Shown,
    Hidden,
}

impl From<bool> for PointerVisibility {
    fn from(shown: bool) -> Self {
        if shown { Self::Shown } else { Self::Hidden }
    }
}
