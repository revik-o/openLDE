#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DirectoryKind {
    Fixed,
    Scalable,
    Threshold,
}

impl DirectoryKind {
    pub(crate) fn parse(value: &str) -> Self {
        match value {
            "Fixed" => Self::Fixed,
            "Scalable" => Self::Scalable,
            _ => Self::Threshold,
        }
    }
}
