mod buffer_shape;
mod capture_client;
mod client_result;
mod comparison;
mod constraints;
mod events;
mod finish;
mod frame_outcome;
mod pixels;
mod second_output;

pub use buffer_shape::BufferShape;
pub use capture_client::CaptureClient;
pub use client_result::ClientResult;
pub use comparison::first_difference;
pub use constraints::Constraints;
pub use finish::Finish;
pub use frame_outcome::FrameOutcome;
pub use pixels::{captured_rgb, count_rgb};
pub use second_output::{
    BACKGROUND_COLOUR, PRIMARY_SIZE, PRIMARY_WINDOW_COLOUR, SECOND_SIZE, SECOND_WINDOW_COLOUR,
    start_second_output_scene, top_window_geometry,
};
