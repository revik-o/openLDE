use crate::ImageBuffer;

pub(crate) fn frame_size_text(frame: &ImageBuffer) -> String {
    let (width, height) = frame.dimensions();
    format!("{width}x{height}")
}

pub(crate) fn uniform_colour_text(frame: &ImageBuffer) -> String {
    let mut samples = frame.samples().map(|(_, sample)| *sample);
    let Some(first) = samples.next() else {
        return "mixed".to_owned();
    };
    if samples.all(|sample| sample == first) {
        let [red, green, blue, _] = first;
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        "mixed".to_owned()
    }
}
