use smithay::utils::{Logical, Physical, Point, Rectangle, Size};

pub(crate) type Shown = (Size<i32, Physical>, f64);

#[derive(Clone, Copy)]
pub(crate) struct HostView {
    pub(crate) window: Size<i32, Physical>,
    pub(crate) output: Shown,
}

impl HostView {
    pub(crate) fn output_bounds(self) -> Rectangle<i32, Physical> {
        let (output, _) = self.output;
        Rectangle::from_size(output.to_f64().upscale(self.fit()).to_i32_round())
    }

    pub(crate) fn render_scale(self) -> f64 {
        let (_, scale) = self.output;
        scale * self.fit()
    }

    pub(crate) fn output_location(self, host_pixel: Point<f64, Logical>) -> Point<f64, Logical> {
        host_pixel.downscale(self.render_scale())
    }

    fn fit(self) -> f64 {
        let (output, _) = self.output;
        let horizontal = f64::from(self.window.w) / f64::from(output.w);
        let vertical = f64::from(self.window.h) / f64::from(output.h);
        horizontal.min(vertical)
    }
}
