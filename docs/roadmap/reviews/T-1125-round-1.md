approve

follow-up:
1. crates/compositor/src/xdg_shell_handler.rs:143: `leave_window_list` forgets the timing on unmap, so a window that unmaps and maps again (an application hiding to the tray and showing again) logs a second `window shown` line, timed from the remap's first commit; the brief asks for one line per new window and `docs/architecture/crates/compositor.md` does not say whether a remap counts, so T-1063's probe may count it twice. Either say in the crate page that a remap is logged as a new open, or keep one line per toplevel object.
