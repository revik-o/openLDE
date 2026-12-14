changes required:

1. crates/compositor/src/output_removal.rs:52 breaks the reviewer rule for client input that crashes the compositor. After hotplug, a client can keep its bound `wl_output` and request its xdg-output once the timer destroys the global. Smithay's bound resource holds only a weak reference, so `Output::from_resource` returns `None` and Smithay's xdg-output handler unwraps it. Handle requests for retired outputs safely for as long as their bound resources live.
2. crates/compositor/src/output_removal.rs:94 breaks the brief's window offset rule when the user is dragging a window on the output being removed. The pointer warp runs the active move grab, which computes from its old origin and overwrites the relocated frame. In a headless probe the required x position was 540, but disconnecting during the drag put the window at x = 1080.
3. crates/compositor/src/compositor_state.rs:165 breaks the brief's connect and last-output clauses. Starting with a 1280×800 headless capture, removing the last output, and connecting a 1024×768 replacement returns `Unavailable` before the replacement's global can be announced. The startup capture check still uses the removed output's mode.
4. crates/window_management/src/output_removal.rs:88 breaks the brief's oversized-window rule. A tall window moved from a taller monitor to a shorter one keeps its horizontal offset if its width fits. The brief places its top left corner at the destination's top left corner. Acceptance test 2 only uses an oversized window that exceeds both dimensions, so it misses this case.

follow-up:

1. crates/window_management/tests/placement.rs:1 and crates/window_management/tests/geometry_support/mod.rs:3 fall outside the brief's file list. The test author moved an existing fixture helper so the placement and output removal tests can share it, with the placement assertions preserved. Record that fixture extraction in the brief.
