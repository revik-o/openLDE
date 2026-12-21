approve

follow-up:
1. crates/compositor/src/shown_states.rs:25 (`is_none_or`, used by `may_show_elsewhere` in crates/compositor/src/surface_outputs.rs:76): an output that is placed but has not finished a frame yet counts as "may show" every surface. If such an output never presents (a DRM screen stuck in its retry path right after it connects, or a headless test screen that is never presented), a window that no output draws gets no fallback frame callbacks until that output presents. On real hardware every placed output presents soon after it connects, so this does not block.
2. crates/compositor/src/frame_feedback.rs:68 (`report_presented`): on DRM the feedback is now marked presented when the flip completes, but it still uses `clock.now()` and sequence 0 instead of the vblank time and sequence from the DRM event metadata, as anvil's `udev.rs` does. The brief does not ask for this, and the crate page already says that no backend sets `Vsync`.
