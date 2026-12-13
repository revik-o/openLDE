approve

follow-up:
1. crates/compositor/tests/decorations.rs:262: in `server_side_mode_survives_a_remap`, `client.configured_mode()` still holds the `ServerSide` configure from the first map, so this part of the assertion would pass even if no decoration configure followed the remap; only the snapshot half checks the behaviour. The test should clear the recorded mode before the remap (test author; tests only grow).
2. docs/state/QUESTIONS.md:1408: Q-0062 has no `Answer:` line, but b48e686 on main already set T-1127's crate to `packaging` (option A); the lead should record the answer.
