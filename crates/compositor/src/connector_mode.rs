use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectorMode {
    pub width: u32,
    pub height: u32,
    pub refresh_millihertz: u32,
    pub preferred: bool,
}
