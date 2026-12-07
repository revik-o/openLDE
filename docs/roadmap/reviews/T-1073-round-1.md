approve

follow-up:
1. docs/architecture/crates/compositor.md:18 says `compositor_stops_cleanly_when_asked` binds its socket under `CARGO_TARGET_TMPDIR`; since 7b8d6f2 (ADR-0026) it binds in a `TempDir` under `XDG_RUNTIME_DIR`, so the sentence is stale (Definition of done: crate page current). The lead can reword it to past tense in the squash commit.
2. crates/compositor/src/compositor_thread.rs:18: the branch of the headless `run_until` that returns because the compositor thread ended by itself (the `ended` channel closing) has no test; only the SIGTERM branch is covered, by `crates/session/tests/backend_choice.rs`. A test author task could make the thread fail, for example through a closed request channel or an injected loop error, and check that `run_until` returns that thread's error.
3. The journal's acceptance-1 run (200 runs, 0 failures, 14 busy processes) used the binary from ad6758f, whose socket was still on ext4. ADR-0026 only removes the filesystem wait, so the result still holds. One more 200-run loop on the merged binary, run when the machine is idle and the user is not working, would confirm it.
