changes required:
1. crates/compositor/src/offscreen_output.rs:46 breaks the brief’s background-colour requirement. A 32767×1 or 1×32767 output returns `Ok` with transparent black pixels for the configured colour `[18, 22, 28, 255]`. Return `CompositorError::Unavailable` for dimensions Pixman cannot render correctly or render those dimensions correctly.
