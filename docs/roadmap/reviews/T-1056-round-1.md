approve

follow-up:
1. crates/end_to_end_testing/src/output_capture.rs:35: the `wl_output` globals from `refresh` are zipped by position with the descriptions `OutputEvents::collect` reads after a later roundtrip; an output removed between the two (hotplug during `connect`) pairs a global with the wrong name. A test fixture only meets the project's own compositor, so not blocking; carrying the global name in `OutputDescription`, or collecting both from one snapshot, would remove the pairing.
2. crates/end_to_end_testing/src/capture_session.rs:79: `finish.ok_or(TestClientError::InvalidDimensions)` cannot be reached after `wait_until` succeeded, and if it were, the variant would misname the cause; line 115 writes `4` where `BYTES_PER_PIXEL` already exists (KISS, DRY).
3. crates/end_to_end_testing/src/capture_session.rs:32: each `capture` binds a new `wl_output` at version 1, which has no `release`, so every capture leaves one output object on the connection until it closes; binding version 3 or higher and releasing it with the other objects keeps a long-lived `OutputCapture` (the later QEMU scenario runner) clean.
