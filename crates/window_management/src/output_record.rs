use bon::Builder;
use num_traits::ToPrimitive;

use crate::{OutputIdentifier, Size};

#[derive(Builder, Debug)]
pub struct OutputRecord {
    pub identifier: OutputIdentifier,
    #[builder(into)]
    pub name: String,
    pub pixel_width: u32,
    pub pixel_height: u32,
    #[builder(default = 60_000)]
    pub refresh_millihertz: u32,
    pub scale: f64,
}

impl OutputRecord {
    pub(crate) fn logical_size(&self) -> Option<Size> {
        let width = self.logical_length(self.pixel_width)?;
        let height = self.logical_length(self.pixel_height)?;
        Some(Size::new(width, height))
    }

    fn logical_length(&self, pixels: u32) -> Option<i32> {
        if !self.scale.is_finite() || self.scale <= 0.0 {
            return None;
        }
        (f64::from(pixels) / self.scale)
            .round()
            .to_i32()
            .filter(|length| *length > 0)
    }
}
