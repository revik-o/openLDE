use openlde_window_management::{OutputIdentifier, OutputRecord};

use crate::HeadlessOutput;

pub(crate) fn default_output(headless_output: Option<HeadlessOutput>) -> OutputRecord {
    let screen = headless_output.unwrap_or_else(|| {
        HeadlessOutput::builder()
            .width(1920)
            .height(1080)
            .scale(1.0)
            .build()
    });
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(0))
        .name("HEADLESS-1")
        .pixel_width(screen.width)
        .pixel_height(screen.height)
        .scale(screen.scale)
        .build()
}
