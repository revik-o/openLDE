use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, PartialEq)]
pub struct HeadlessOutput {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

impl Default for HeadlessOutput {
    fn default() -> Self {
        Self::builder().width(640).height(480).scale(1.0).build()
    }
}
