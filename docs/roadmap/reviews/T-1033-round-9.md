approve

Round 9 reviews the merge of main (T-1143) in 9f1df33d and 86c496de, which the lead adopted in
83a3a233. `scripts/check` is green (reviewer run, 2026-12-16 04:16 UTC, tests 516 s). The
merged T-1143 test files are the same as main's, the fullscreen tests are the same as at round 8,
and every changed file is on the brief's list.

The resolution keeps both behaviours:
- `HeadlessState::follow_output` runs T-1143's `follow_layout` and then the branch's
  `cover_fullscreen_windows`. `refit_held` still skips a fullscreen window on the changed output,
  and the window then covers the output that holds the centre of its old frame.
- On an output that moved, `follow_output_move` shifts `fullscreen_geometry` too. `apply_frame`
  sends a configure because the window is covering, and `cover_fullscreen_windows` afterwards
  finds the frame already equal to the output, so it changes nothing.
- `move_record` now sets the floating, maximized and fullscreen rectangles directly. For floating
  and maximized windows this does what main's restore, maximize and `set_state` sequence did: the
  state is kept and so is a minimized window's maximized rectangle. Removal and a neighbour's
  move use the same function.
- The crate pages describe the merged behaviour.

follow-up:
1. crates/compositor/src/window_registry/output_changes.rs:111 with crates/compositor/src/fullscreen.rs:79:
   when a fullscreen window's own output shrinks to less than half its old width (3840 to 1920
   logical) and another output sits to its right, `refit_held` skips the window, and
   `cover_fullscreen_windows` covers the neighbour that now holds the centre of the old frame.
   This is reached only through `change_host` in tests or a multi-output mode change, and no
   backend sends one yet: the nested backend has a single output. The implementer noted it in
   the 04:06 journal entry; it belongs to T-1144.
2. crates/window_management/src/output_removal.rs:104 via `follow_output_move`: a window
   maximized on output A and fullscreen on output B, where A's mode change moves B. The whole
   record is shifted by B's offset, so its maximized and floating rectangles on A move as well,
   and leaving fullscreen maximizes it to a shifted rectangle. Reaching it needs the same
   multi-output mode change. The brief's Notes give a fullscreen window and a neighbour's mode
   change to T-1144.
