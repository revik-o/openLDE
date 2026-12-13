changes required:

1. crates/compositor/src/host_following.rs:30 breaks the brief's host-loss goal. Stopping the Wayland host while `openlde --nested` is running still produced 29 `Io error: Broken pipe` lines on the nested process's stderr before it exited. Suppress the burst on host disconnect and make the acceptance test check stderr.
2. crates/session/tests/nested_session.rs:189 breaks acceptance test 1. When the host stops, the test waits up to four seconds via `EXIT_DEADLINE`, so a nested session that exits after three seconds would pass the test despite the brief's two-second limit.
