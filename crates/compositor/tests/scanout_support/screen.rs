use openlde_compositor::CompositorError;
use openlde_window_management::{OutputIdentifier, OutputRecord};

use crate::screens_support::start_with_outputs;
use crate::temporary_compositor::TemporaryCompositor;

const SCREEN_IDENTIFIER: u64 = 1;
pub const SCREEN_WIDTH: u32 = 640;
pub const SCREEN_HEIGHT: u32 = 480;

pub fn screen_identifier() -> OutputIdentifier {
    OutputIdentifier::new(SCREEN_IDENTIFIER)
}

pub fn start_one_screen(name: &str) -> Result<TemporaryCompositor, CompositorError> {
    let screen = OutputRecord::builder()
        .identifier(screen_identifier())
        .name("SCANOUT-1")
        .pixel_width(SCREEN_WIDTH)
        .pixel_height(SCREEN_HEIGHT)
        .scale(1.0)
        .build();
    start_with_outputs(name, vec![screen])
}
