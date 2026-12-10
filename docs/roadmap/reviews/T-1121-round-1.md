approve

follow-up:
1. crates/end_to_end_testing/src/captured_process.rs:39 sometimes gives the wrong reason. If the drain thread takes longer than two `STANDARD_ERROR_DEADLINE` waits (2 × 250 ms) to read a pipe that has already closed, `kill_process_group` finds an empty group and fails. The drop then prints "a process outside process group N still holds the standard error pipe" although nothing holds it. This happens only on a heavily loaded machine, and only in a failing test's output.
2. crates/end_to_end_testing/src/captured_process.rs:18 `process_group(0)` takes every captured process out of the terminal's foreground group. So Ctrl-C during `scripts/test` no longer reaches a nested openlde, and since `Drop` does not run on SIGINT, its window stays open in the user's session. The brief asked for this design and the crate page documents it; a later task could end these groups when the test binary is interrupted.
