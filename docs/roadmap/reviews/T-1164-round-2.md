approve

follow-up:
1. crates/compositor/src/pointer_cursor.rs:122: a cursor surface still goes through Smithay's `render_elements_from_surface_tree`, so a headless cursor surface with a refused dmabuf is still imported on every draw (round 1 follow-up 2, left out of scope by the lead). Reached only by a client that sets a dmabuf cursor in a headless or capture draw, which is rare.
