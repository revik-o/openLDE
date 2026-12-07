approve

Reviewed by claude-opus-5-5 under the same-vendor exception of Q-0028 (option B); the task
gets a Codex review after 2026-12-11.

Checked: `scripts/check` green at ab003d6. The three acceptance tests in
`crates/compositor/tests/cursor.rs` run in a child process with the fixture theme and pass.
Removing `.chain(cursor_surface)` from `crates/compositor/src/frame_feedback.rs` makes
`client_cursor_surface_gets_frame_callbacks` fail, so test 3 exercises round 1 item 2. Round 1
item 1 is fixed: `visible_state` (arrangement, pointer location, cursor status) is compared
around each nested and DRM input event, so pointer motion and a restored default arrow ask
for a redraw. Follow-ups 1 (nominal buffer scale), 2 (DRM pointer centred at startup) and 4
(`Scene::assemble`) are done.

follow-up:
1. crates/compositor/src/pointer_cursor.rs:37 and :76: a client that destroys its cursor surface while it keeps pointer focus leaves the status at `Surface(dead)`, so no cursor is drawn until the pointer leaves the window; anvil falls back to the default arrow when the cursor surface is no longer alive.
2. crates/compositor/src/surface_handlers.rs:47: a commit on a cursor surface does not subtract the buffer offset (`wl_surface.attach` dx/dy or `wl_surface.offset`) from the `CursorImageAttributes` hotspot as anvil's commit handler does, so a client that moves its hotspot that way, as `wl_pointer.set_cursor` allows, gets the image drawn at the old hotspot.
3. crates/compositor/src/cursor_images.rs:81: animated theme cursors (`wait`, `progress` in most themes) show only their first frame; the brief does not ask for animation, but the busy cursor looks frozen.
