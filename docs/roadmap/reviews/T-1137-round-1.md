approve

follow-up:
1. docs/architecture/crates/end_to_end_testing.md:264 still says tests that keep their sockets under `CARGO_TARGET_TMPDIR` use `process_runtime_directory`; after this change only the helper's own test, `crates/end_to_end_testing/tests/runtime_directory.rs:22`, calls it. The page is outside the brief's file list. Either reword the paragraph or remove the helper and its public-interface entry in a later task.
2. crates/shell_interface/tests/approved_image/mod.rs still writes to a fixed `title_bar_snapshot` directory under `CARGO_TARGET_TMPDIR`, so two copies of that test binary share it. The goal of this brief covers that, but its file list does not.
3. crates/compositor/tests/window_list_support/mod.rs:130: two `RenamableWindow`s mapped in the same test, as at `window_list_integration.rs:153`, open the same `renamable-buffer` file with `truncate(false)`. They never write to it, so nothing visible changes. Each window could get its own file name.

notes:
- `scripts/check` is green on 9b1ecdfa (run by the reviewer, 2026-12-14 06:55 UTC).
- Acceptance test 4 was checked by mutation. With `bridge.install()` replaced by `drop(bridge)` in `crates/session/src/main.rs`, `host_loss_reaches_the_session_log_through_the_bridge` fails at `nested_session.rs:251`. With the bridge restored it passes. `install_logging` uses `set_global_default`, which installs no `LogTracer`, so only `LogBridge` brings `wayland_backend` records in.
- Item 3 is a real fix. In edition 2024 the old closure captured only the `running.running` field, so the `TempDir` was dropped when `how_it_ended` returned, while the compositor thread was still running. `let compositor = running;` moves the whole `TemporaryCompositor` into the thread.
- `host_loss_leaves_no_burst_of_broken_pipe_errors` now gets its host-loss setup from `standard_error_after_host_loss` (jscpd). Its assertions did not change. `.unwrap()` on `host.stop()` became `.expect("lose the host")` through the helper, which tests the same thing.
- Only files the brief lists changed, apart from the state files.
