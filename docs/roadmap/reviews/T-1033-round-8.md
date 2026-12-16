approve

follow-up:
1. crates/compositor/src/window_registry/covering.rs:604 — T-1144. `WindowRegistry::fullscreen` forgets the return place, so a second fullscreen request while the maximized output is unplugged loses that output (review round 7 item 1).
2. crates/compositor/src/window_layer.rs:32 — T-1145. Popups of a fullscreen window are not cut to its output while the old buffer is still committed (review round 7 item 2).
3. crates/compositor/src/xdg_shell_handler.rs:235 — T-1144. An early fullscreen request whose output is unplugged before the first commit still uses that output's size (review round 6 item 1).
4. crates/compositor/src/fullscreen.rs:161 — T-1144. `output_area_holding` picks the output by the old frame's centre, so a mode change on another output can move a fullscreen window (review round 6 item 2).
5. crates/compositor/src/render_list.rs:445 — T-1145. The black fill and the clip use logical bounds, so at fractional scales they can be one physical column off the output edge (review round 5 items 1 and 2).
