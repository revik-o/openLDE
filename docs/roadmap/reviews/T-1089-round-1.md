approve

follow-up:
1. crates/compositor/src/pointer_cursor.rs:35: the destroyed cursor surface fallback has no test; a client that sets a cursor surface, destroys it and keeps pointer focus should see the default arrow in the headless capture (tests only grow, so the test author adds it).
2. crates/compositor/src/visible_state.rs:20: the visible state compares the stored `CursorImageStatus`, not `PointerCursor::drawn_status`, so on DRM a cursor surface destroyed while the pointer stands still sends no `ContentChanged` and the arrow appears only at the next motion or other redraw.
3. crates/compositor/src/pointer_cursor.rs:85: the `!surface.alive()` guard in `surface_elements` is unreachable now that `drawn_status` replaces a dead surface, and `surface` and `drawn_status` repeat the same alive match (KISS).
4. crates/compositor/src/drm_input.rs:42: `apply_input(action).ok()` drops a Ctrl+Alt+F<n> shortcut when flushing the clients fails, so the key is swallowed and no terminal switch happens; reached only when a client socket write fails during that keystroke.
