changes required:

1. `crates/compositor/src/offscreen_output.rs:101` breaks the brief’s `render_frame` requirement. With the default builder, mapping a 200 × 100 window places it at (860, 490) on the advertised 1920 × 1080 output. The 640 × 480 capture stays entirely background and reports no damage after the window maps. Align the default placement and capture bounds and cover the default builder path in the acceptance tests.
2. `crates/compositor/src/render_list.rs:44` and `crates/compositor/src/render_list.rs:52` break rule 5 (KISS). Each frame with mapped windows scans the registry once per shell toplevel, clones the window records, then searches the list again per record for geometry. The registry already owns the window list and the surfaces keyed by identifier. Use those entries in stacking order to avoid two quadratic passes and per-frame title copies.
3. `crates/compositor/src/lib.rs:8` breaks the brief’s “Files that may change” clause. Capturing mapped windows relies on the module declaration added here. Have the lead resolve Q-T1013-1 by listing this file in the brief and authorize the files needed for changes 1 and 2.

follow-up:

1. `crates/compositor/tests/render_windows.rs:172` checks damage coverage after the second window maps onto a previously captured frame. Assert the pixels in that frame as well to catch a regression that reports damage but leaves the previous pixels in place.
