approve

follow-up:
1. crates/end_to_end_testing/tests/fake_compositor/mod.rs:107 still calls `process_runtime_directory` under `CARGO_TARGET_TMPDIR`; every `scripts/check` run adds `target/tmp/fake-<pid>` directories (five more during this review), which is ADR-0026's leak in the other crate's fixture.
2. crates/compositor/tests/window_list_support/mod.rs:124 writes a fixed-name file `CARGO_TARGET_TMPDIR/renamable-buffer`; two copies of `window_list_integration` running at once share and rewrite the same buffer file, the problem T-1116 fixed for the cursor themes.
3. crates/compositor/tests/frame_retry.rs:294 moves only `running.running` into the spawned thread, so the `TempDir` is removed when `how_it_ended` returns even if the compositor thread is still running after the `RETRY_DEADLINE` timeout; the test has already failed by then, so it is only untidy.
4. docs/roadmap/briefs/T-1134.md acceptance test 2 names `scripts/test openlde_compositor`, which is a test name filter and does not select the crate; later briefs should name `cargo test -p openlde_compositor` or the filter that matches.
