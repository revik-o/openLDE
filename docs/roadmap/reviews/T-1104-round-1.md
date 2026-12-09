approve

follow-up:
1. crates/end_to_end_testing/src/test_client.rs:108 and crates/end_to_end_testing/src/window_queue.rs:138 (with docs/architecture/crates/end_to_end_testing.md): the test author added `TestClient::request_maximize` (commit a917e3a), but the brief's "Files that may change" does not list the end_to_end_testing crate. It is test-only support for `maximized_window_corners_are_square`, and its crate page and public-interface block are current. Since ADR-0037 moved that test to T-1029, the lead should either add the crate to the T-1104 file list or give the helper to T-1029.
2. crates/compositor/src/render_list.rs:163: every frame, `clipped_elements` builds the surface tree's render elements once per mask piece. For a 5 px radius that is about 35 crops per decorated window. Before many windows or HiDPI scales make it noticeable, measure the frame cost and consider a GLES clip shader like niri's `clipped_surface`, which the brief's notes mention.
3. crates/compositor/src/pointer_handling.rs:180: hit testing ignores the corner mask. A pointer over the transparent bottom corner pixels of a server-side window still reaches the client instead of the window below.
