approve

follow-up:
1. crates/compositor/tests/decorations.rs:1: the behaviours fixed after rounds 1 and 2 have no regression test: the snapshot keeps the committed mode until the client acknowledges a `ClientSide` configure and commits, a window with no preference that unmaps and remaps with the same decoration object is configured `ServerSide` again, and a window that destroys its decoration object while unmapped is `ClientSide` on remap. A test author should add them; acceptance tests stay as they are.
2. crates/compositor/src/decoration_handler.rs:23 breaks KISS: Smithay's `xdg_toplevel_pre_commit_hook` has already set the pending and acknowledged `decoration_mode` to `None` before `decoration_destroyed` runs, so this `with_pending_state` call does nothing.
