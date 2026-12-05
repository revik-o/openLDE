changes required:
1. crates/compositor/src/offscreen_output.rs:42 breaks rule 9 and the brief’s `render_frame` error contract. A zero width or height reaches Pixman readback with a null pixel buffer and aborts the compositor process in debug builds. Return `CompositorError::Unavailable` for zero dimensions before calling Pixman.
