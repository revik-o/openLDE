approve

follow-up:

1. crates/end_to_end_testing/tests/fake_compositor/surface_data.rs:79, fixture robustness. When a client requests `wl_surface.frame` to pace redraws, the fixture leaves the new callback uninitialized and the Wayland server panics.
2. crates/end_to_end_testing/tests/fake_compositor/shell.rs:28, fixture robustness. When a client creates an `xdg_positioner` to open a menu, the fixture leaves the new object uninitialized and the Wayland server panics. The `xdg_surface.get_popup` handler at line 44 has the same gap.
3. crates/end_to_end_testing/tests/fake_compositor/mod.rs:52, fixture robustness. When a client repeatedly commits shared-memory redraws while the test leaves captures unread, the channel retains a full pixel copy of every commit and can exhaust the fixture’s memory.
