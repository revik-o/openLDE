changes required:

1. `crates/compositor/src/nested_backend.rs:259` breaks the brief’s next-frame stacking requirement. With two idle, overlapping Wayland clients in `scripts/run_nested`, clicking the exposed part of the lower window moves keyboard focus without scheduling a redraw. The overlap still shows the upper window until an unrelated client request triggers a redraw. The headless acceptance test calls `render_frame()` directly and bypasses redraw scheduling.
