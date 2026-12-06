changes required:

1. `crates/compositor/src/frame_feedback.rs:42` breaks the brief’s presentation feedback clause. When an opaque window fully covers a client, the feedback traversal reports `Presented` for the surface Smithay skipped. A headless probe reproduced this with two `XRGB8888` windows. Use the renderer’s visibility results for presentation feedback and keep delivering frame callbacks to covered surfaces.
2. `crates/compositor/src/nested_backend.rs:202` breaks the brief’s requirement to tell clients when a frame was shown. When a Wayland host delays drawing the new buffer, the nested compositor sends `Presented` as soon as the EGL swap returns. In a probe, the host rendered only the initial background buffer, yet the nested client received `Presented` for the subsequent swap. Complete presentation feedback using the host’s presentation outcome.
3. `crates/compositor/src/frame_feedback.rs:28` breaks the `wp_presentation` requirement that `Vsync` represent hardware synchronization to vertical retrace. A client requesting feedback for a software-only headless Pixman capture receives `Vsync`. Set the flag only when the backend establishes that guarantee.
4. `crates/compositor/tests/frame_timing.rs:121` leaves acceptance test 3 unverified for surfaces the renderer skips. The test relies on opaque pixels in an `ARGB8888` buffer. Smithay needs an opaque region to cull surfaces behind that buffer, so the test would pass if callbacks were restricted to surfaces Smithay considers visible. Give the covering window an opaque region or an `XRGB8888` buffer so the lower window is culled.

follow-up:

1. `docs/architecture/crates/compositor.md:59` misses the crate documentation checklist. The nested backend section still tells readers that clients waiting on frame callbacks show only their first frame. Update it to reflect that the nested compositor now delivers frame callbacks.
