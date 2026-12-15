changes required:
1. crates/compositor/tests/maximize_output_changes.rs:179 breaks acceptance test 4. If the maximize request leaves the window floating on the secondary, `observe_once_shown` times out and the test uses the floating frame as its expected baseline. A scratch copy passed with the maximize request omitted. Assert that the secondary window has the expected maximized state, frame, and configured size before resizing the primary.
2. crates/compositor/src/output_registry.rs:86 breaks the brief’s “Files that may change” limit. Resizing a nested host uses new output lookup methods in a source file the brief does not list. Keep the change within the listed files or have the lead explicitly include this file in the brief.

follow-up:
1. crates/compositor/src/output_registry.rs:116 leaves clients with a stale position for the secondary when the primary’s width changes. `OutputLayout` moves the secondary horizontally, but `reconfigure` announces only the primary’s geometry. Reconciling output positions and window placement after a width change is separate from the brief’s refit of windows on the changed output.
