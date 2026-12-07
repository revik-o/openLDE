use openlde_compositor::CapturedFrame;

pub fn pixels_where(
    frame: &CapturedFrame,
    positions: &[(u32, u32)],
    condition: impl Fn([u8; 4]) -> bool,
) -> usize {
    positions
        .iter()
        .filter(|(x, y)| frame.pixel_at(*x, *y).is_some_and(&condition))
        .count()
}

pub fn whole_frame_pixels(frame: &CapturedFrame) -> Vec<(u32, u32)> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .collect()
}

pub fn area_pixels((left, top, width, height): (i32, i32, u32, u32)) -> Vec<(u32, u32)> {
    (top..top + height.cast_signed())
        .flat_map(|y| (left..left + width.cast_signed()).map(move |x| (x, y)))
        .filter_map(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
        .collect()
}
