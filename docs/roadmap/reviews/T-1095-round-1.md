approve

follow-up:
1. crates/end_to_end_testing/src/process_exit.rs:17: `terminate_within` is a third exit-polling loop beside the new `wait_for_exit` (brief goal: "no copy of either exists"). It reads the deadline after `try_wait`, so a test process frozen between the two reports `TimedOut` for a child that exited in time (ADR-0027). It could be `kill_process` followed by `wait_for_exit(process, timeout)?.ok_or(NestedSessionError::TimedOut)`. Reached only when the `NestedSession` test helper is descheduled in that window under load.
2. crates/compositor/tests/nested_drop.rs:21 and crates/compositor/tests/nested_resize_support/hosted_run.rs:137: these runtime directories are still built by hand under `temp_dir()` with a fixed name, not through `runtime_directory` under `XDG_RUNTIME_DIR` (ADR-0026, T-1094). The brief does not list them; a full /tmp or a leftover directory from a killed run reaches it.
