approve

follow-up:
1. crates/end_to_end_testing/src/captured_process.rs:13: `ProcessGuards` has no methods or role of its own; it only groups two of `CapturedProcess`'s three fields instead of deriving a private `bon::Builder` on `CapturedProcess` (as `TestClient` and `TestWindow` do).
2. crates/end_to_end_testing/tests/spawn_statements/mod.rs:6: `STANDARD_ERROR_IS_SET` matches `CapturedProcess::start(` and not `CapturedProcess::start_with_drain_delay(`, so a caller of `start_with_drain_delay` (`crates/end_to_end_testing/tests/captured_process_support/mod.rs:242`) must pass a redundant `.stderr(Stdio::piped())` that `start_with_drain_delay` overwrites.
3. crates/end_to_end_testing/src/captured_process.rs:33: `child` is spawned in its own process group before `GroupGuardian::start` runs on line 34, so a `SIGINT` arriving in the sub-millisecond gap between the two spawns leaves the child unguarded.
