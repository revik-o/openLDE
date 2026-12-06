use openlde_compositor::CapturedFrame;

fn is_window_colour([red, green, blue, _]: [u8; 4]) -> bool {
    green > 200 && red < 50 && blue < 50
}

pub fn window_pixel_count(frame: &CapturedFrame) -> u64 {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .filter(|&(x, y)| frame.pixel_at(x, y).is_some_and(is_window_colour))
        .count()
        .try_into()
        .unwrap_or(u64::MAX)
}
