#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OutputIdentifier(u64);

impl OutputIdentifier {
    pub fn new(identifier: u64) -> Self {
        Self(identifier)
    }
}
