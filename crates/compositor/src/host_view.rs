use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::utils::{Logical, Physical, Point, Size};

use crate::CompositorError;

const OUTPUT_NAME: &str = "NESTED-1";

#[derive(Clone, Copy)]
pub(crate) struct HostView {
    pub(crate) scale: f64,
}

impl HostView {
    pub(crate) fn output_location(self, host_pixel: Point<f64, Logical>) -> Point<f64, Logical> {
        host_pixel.downscale(self.scale)
    }

    pub(crate) fn output_record(
        self,
        window: Size<i32, Physical>,
    ) -> Result<OutputRecord, CompositorError> {
        let pixels = |length: i32| u32::try_from(length).map_err(|_| CompositorError::Unavailable);
        Ok(OutputRecord::builder()
            .identifier(OutputIdentifier::new(0))
            .name(OUTPUT_NAME)
            .pixel_width(pixels(window.w)?)
            .pixel_height(pixels(window.h)?)
            .scale(self.scale)
            .build())
    }
}
