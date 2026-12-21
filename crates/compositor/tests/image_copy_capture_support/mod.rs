mod assertions;
mod buffer_shape;
mod capture_client;
mod client_result;
mod comparison;
mod constraints;
mod counted_compositor;
mod damage;
mod events;
mod finish;
mod frame_outcome;
mod own_damage;
mod pixels;
mod pointer_area;
mod saved_png;
mod scene;
mod second_output;

pub use assertions::{assert_capture_globals_advertised, assert_matches_render};
pub use buffer_shape::BufferShape;
pub use capture_client::CaptureClient;
pub use client_result::ClientResult;
pub use comparison::first_difference;
pub use constraints::Constraints;
pub use counted_compositor::start_counted_compositor;
pub use damage::{DamageRegion, damage_covers, damaged_area};
pub use finish::Finish;
pub use frame_outcome::FrameOutcome;
pub use own_damage::{OwnDamage, observe_own_damage};
pub use pixels::{
    PADDING_SENTINEL, captured_rgb, count_rgb, count_rgb_in_area, padding_bytes, pixel_bytes, rgb,
};
pub use pointer_area::captured_pointer_pixels;
pub use saved_png::{HEADLESS_OUTPUT, save_capture_and_compare_with_render};
pub use scene::{LOWER_COLOUR, assert_wrong_shape_fails_then_full_capture_succeeds, start_scene};
pub use second_output::{
    BACKGROUND_COLOUR, PRIMARY_WINDOW_COLOUR, SECOND_SIZE, SECOND_WINDOW_COLOUR, grow_window,
    second_output_point, start_second_output_scene, top_window_geometry,
};
