changes required:

1. `crates/compositor/src/frame_feedback.rs:55` breaks the brief’s presentation feedback clause. After a covered client replaces a frame without requesting new feedback, uncovering the window reports `Presented` for the superseded frame. A headless probe captured the cover followed by the replacement buffer. Discard feedback for superseded commits even when the replacement requests no feedback. Update `docs/architecture/crates/compositor.md:47` to describe when covered feedback is discarded.
