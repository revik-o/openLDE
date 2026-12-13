const REFERENCE_LONG_SIDE: f64 = 1920.0;
const REFERENCE_SHORT_SIDE: f64 = 1080.0;
const STEPS_PER_WHOLE: f64 = 4.0;
const SMALLEST_SCALE: f64 = 1.0;
const LARGEST_SCALE: f64 = 3.0;

#[must_use]
pub fn automatic_scale(pixel_width: u32, pixel_height: u32) -> f64 {
    let long_side = f64::from(pixel_width.max(pixel_height));
    let short_side = f64::from(pixel_width.min(pixel_height));
    let fit = (long_side / REFERENCE_LONG_SIDE).min(short_side / REFERENCE_SHORT_SIDE);
    ((fit * STEPS_PER_WHOLE).round() / STEPS_PER_WHOLE).clamp(SMALLEST_SCALE, LARGEST_SCALE)
}
