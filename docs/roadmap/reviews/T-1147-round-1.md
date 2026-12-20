approve

follow-up:
1. crates/window_management/src/fullscreen_place.rs:22: the floating branch of `unplugged_return` (the offset inside the saved return area) is not covered by any test. It is reached when a floating window on A goes fullscreen on B, A is unplugged, the window leaves fullscreen, and A comes back. The acceptance test only covers the maximized case.
2. crates/compositor/src/fullscreen.rs:149: when the client unsets fullscreen while no output at all is connected, `returned` is `None`. `restore_fullscreen_place` is then skipped and `restore` drops the saved place, so the window has no return place when its monitor is plugged in again. This is reached by a client leaving fullscreen while the only monitor is unplugged. The behaviour is the same as before this change, and the brief's two-output scenario does not cover it.
