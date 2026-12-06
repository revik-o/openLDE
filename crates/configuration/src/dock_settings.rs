#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DockSettings {
    pub auto_hide: bool,
}

impl Default for DockSettings {
    fn default() -> Self {
        Self { auto_hide: true }
    }
}
