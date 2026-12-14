changes required:

1. crates/compositor/src/output_registry.rs:83 breaks the brief's requirement that no window be lost off screen. Drag a 400×180 window to (1000, 800) with a 1280×720 output on the left and a 1280×1080 output on the right, then disconnect the right output. The window was visible only on the right, but its centre falls inside the left output's extended column. A headless Wayland probe confirmed that its frame stays at (1000, 800), entirely below the surviving output. Cover this layout in the hotplug acceptance tests.

follow-up:

1. crates/compositor/Cargo.toml:26 and crates/compositor/tests/screens_support/mod.rs:14 fall outside the brief's file list. Acceptance tests 9 and 11 use the xdg-output protocol feature and the shared capture setup. Record those changes and the `maximize_window` test entry point at crates/compositor/src/running_compositor.rs:44 in the brief.
2. crates/compositor/src/output_removal.rs:23 retains each retired output for the compositor's lifetime, including after the timer has removed the global and all clients have released their resources. Reclaim retired outputs once both conditions hold.
3. crates/compositor/src/compositor_state.rs:172 only places windows awaiting their first geometry. When a smaller output connects after the last one was disconnected, existing windows can remain outside the replacement's bounds. The round 2 replacement clause covers its announcement to clients.
