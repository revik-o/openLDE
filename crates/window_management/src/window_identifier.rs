#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WindowIdentifier(u64);

impl WindowIdentifier {
    pub fn new(identifier: u64) -> Self {
        Self(identifier)
    }
}
