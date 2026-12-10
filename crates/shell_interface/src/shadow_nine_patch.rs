use bon::Builder;
use openlde_theme::Shadow;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Transform};

use crate::box_blur::box_blurred;
use crate::{PaintedImage, ShellImage};

const STRETCHED_STRIP: u32 = 4;
const CIRCLE_HANDLE: f32 = 0.5523;
const FULL_COVERAGE: u32 = 257;

#[derive(Builder, Clone, Copy)]
pub struct ShadowNinePatch {
    shadow: Shadow,
    corner_radius: u32,
    scale: f64,
}

impl ShadowNinePatch {
    pub fn paint(&self) -> PaintedImage {
        let margin = self.in_pixels(self.shadow.blur_radius());
        let radius = self.in_pixels(self.corner_radius);
        let inset = 2 * margin + radius;
        let side = 2 * inset + STRETCHED_STRIP;
        let mask = window_mask(side, (margin, radius));
        let rgba = blurred(mask, side, margin.saturating_sub(1))
            .into_iter()
            .flat_map(|coverage| [0, 0, 0, self.alpha(coverage)])
            .collect();
        let image = ShellImage::builder()
            .width(side)
            .height(side)
            .rgba(rgba)
            .build();
        PaintedImage::new(image, (inset, inset, inset, inset))
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a non-negative length in pixels is rounded to whole pixels"
    )]
    fn in_pixels(&self, length: u32) -> u32 {
        (f64::from(length) * self.scale).round() as u32
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "coverage and opacity give a value from 0 to 255"
    )]
    fn alpha(&self, coverage: u32) -> u8 {
        let full = (u32::from(u8::MAX) * FULL_COVERAGE) as f32;
        (coverage as f32 / full * self.shadow.opacity() * f32::from(u8::MAX)).round() as u8
    }
}

fn blurred(mask: Vec<u32>, side: u32, reach: u32) -> Vec<u32> {
    let side = usize::try_from(side).unwrap_or_default();
    [reach / 3, (reach + 1) / 3, reach.div_ceil(3)]
        .into_iter()
        .filter_map(|radius| usize::try_from(radius).ok())
        .fold(mask, |pixels, radius| box_blurred(pixels, side, radius))
}

#[expect(
    clippy::cast_precision_loss,
    reason = "pixel geometry uses floating point"
)]
fn window_mask(side: u32, (margin, radius): (u32, u32)) -> Vec<u32> {
    let Some(mut canvas) = Pixmap::new(side, side) else {
        return Vec::new();
    };
    let edges = (margin as f32, side.saturating_sub(margin) as f32);
    if let Some(shape) = rounded_square(edges, radius as f32) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(0, 0, 0, u8::MAX);
        paint.anti_alias = true;
        canvas.fill_path(
            &shape,
            &paint,
            FillRule::default(),
            Transform::identity(),
            None,
        );
    }
    canvas
        .pixels()
        .iter()
        .map(|pixel| u32::from(pixel.alpha()) * FULL_COVERAGE)
        .collect()
}

fn rounded_square((start, end): (f32, f32), radius: f32) -> Option<Path> {
    let (near, far) = (start + radius, end - radius);
    let control = radius * (1.0 - CIRCLE_HANDLE);
    let (low, high) = (start + control, end - control);
    let mut path = PathBuilder::new();
    path.move_to(near, start);
    path.line_to(far, start);
    path.cubic_to(high, start, end, low, end, near);
    path.line_to(end, far);
    path.cubic_to(end, high, high, end, far, end);
    path.line_to(near, end);
    path.cubic_to(low, end, start, high, start, far);
    path.line_to(start, near);
    path.cubic_to(start, low, low, start, near, start);
    path.close();
    path.finish()
}
