use openlde_compositor::{CapturedFrame, RunningCompositor};

const DEFAULT_BACKGROUND: [u8; 4] = [0, 0, 0, 255];

pub fn differing_pixels(first: &CapturedFrame, second: &CapturedFrame) -> usize {
    (0..first.height())
        .flat_map(|y| (0..first.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| first.pixel_at(x, y) != second.pixel_at(x, y))
        .count()
}

pub fn first_foreground_pixel(frame: &CapturedFrame) -> Option<(u32, u32)> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .find(|&(x, y)| frame.pixel_at(x, y) != Some(DEFAULT_BACKGROUND))
}

pub fn capture_with_pointer_at(running: &RunningCompositor, x: f64) -> Option<CapturedFrame> {
    running.move_pointer_to(x, 300.0).ok()?;
    running.render_frame().ok()
}
