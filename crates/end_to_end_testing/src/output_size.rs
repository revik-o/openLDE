use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, Default, PartialEq)]
pub struct OutputSize {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}
