approve

follow-up:
1. crates/end_to_end_testing/src/captured_process.rs:152 waits up to `STANDARD_ERROR_DEADLINE` (4 s) on every drop when a grandchild the session started (a launched terminal, a client) still holds the standard error pipe, so such a test gets 4 s slower without a failure that says why; reached only when a test leaves a grandchild running.
2. crates/end_to_end_testing/tests/captured_output.rs:383 `starts_openlde_outside_the_helper` is a text scan for `CARGO_BIN_EXE_openlde` or `LIBGL_ALWAYS_SOFTWARE` next to `.spawn()` or `.status()`; a test that starts the session from a helper in another file, or without those markers, passes it unseen. It covers every process test in the tree today.
3. crates/end_to_end_testing/tests/captured_output.rs:353 `run_failing_driver` is one more copy of "run the current test binary again with a marker variable" (compositor/tests/shortcuts.rs:103, session/tests/crash_report.rs:76, shell_interface/tests/panic_boundary.rs:156); fold it into the T-1119 helper.
