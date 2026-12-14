changes required:

1. crates/compositor/src/compositor_state.rs:253 breaks the background-only capture contract in docs/architecture/crates/compositor.md:39. Map a Wayland window, disconnect the last headless output as the brief allows, then call `render_frame`. A headless probe confirmed that the capture still shows the window. Keep its geometry for reconnection and render only the configured background while no output is connected.
