use std::path::Path;

use openlde_compositor::{CapturedFrame, RunningCompositor};
use openlde_end_to_end_testing::{
    ComparisonOutcome, ImageBuffer, ImageComparison, OutputCapture, TestClientError,
};

pub const HEADLESS_OUTPUT: &str = "HEADLESS-1";

pub fn image_of(frame: &CapturedFrame) -> Result<ImageBuffer, String> {
    let pixels = (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
        .map(|(x, y)| frame.pixel_at(x, y).ok_or("a pixel lies outside the frame"))
        .collect::<Result<Vec<[u8; 4]>, &str>>()?;
    ImageBuffer::from_rgba(frame.width(), frame.height(), pixels.into_flattened())
        .map_err(|error| format!("{error:?}"))
}

pub fn save_capture_and_compare_with_render(
    running: &RunningCompositor,
    capture: &OutputCapture,
    file_stem: &str,
) -> Result<ComparisonOutcome, String> {
    let png_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{file_stem}.png"));
    let describe = |error: TestClientError| format!("{error:?}");
    let captured = capture.capture(HEADLESS_OUTPUT).map_err(describe)?;
    captured
        .write_png(&png_path)
        .map_err(|error| format!("{error:?}"))?;
    let rendered = image_of(
        &running
            .render_frame()
            .map_err(|error| format!("{error:?}"))?,
    )?;
    ImageComparison::builder()
        .build()
        .compare_with_file(&rendered, &png_path)
        .map_err(|error| format!("{error:?}"))
}
