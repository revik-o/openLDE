approve

follow-up:
1. crates/compositor/src/compositor_state.rs:270 breaks the names rule in spirit: `render_offscreen_with_cursor(false)` reads as "render with the cursor" while it leaves the pointer out. A name such as `render_primary(draw_cursor)` or `render_offscreen(PointerShown::No)` would say what the argument does. Naming only; it does not block.
2. crates/compositor/src/capture/capture_handlers.rs:88: `with_scene`, the helper that assembles the scene and applies the cursor setting, lives in the capture handlers but `compositor_state.rs` uses it for the render requests too, so the capture file now changes when scene assembly changes. Moving it next to `Scene::assemble` (or into `scene.rs` as a `HeadlessState` method) would keep single responsibility. It is a small file-placement issue and does not block.
