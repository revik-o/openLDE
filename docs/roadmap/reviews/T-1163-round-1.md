approve

follow-up:
1. crates/compositor/src/dmabuf_readiness.rs:14 and crates/compositor/src/drm_syncobj.rs:108 (KISS, efficiency): `wait_for_readable_buffer` calls `pending_dmabuf` and then `pending_acquire_point`, which calls `pending_dmabuf` again. With `wait_for_acquire_point` that makes four `with_states` lookups of the pending buffer on every dmabuf commit. A single helper returning `(Dmabuf, Option<DrmSyncPoint>)` would do it in one. This is not a correctness problem.
2. docs/roadmap/briefs/T-1163.md "Files that may change" (brief scope): the change also touches crates/compositor/src/commit_blockers.rs (new), crates/compositor/src/compositor.rs (one line, `use_loop_handle` in `serve_clients`) and crates/compositor/src/lib.rs (two `mod` lines). Each is needed: the new file holds the extracted `hold_commit` (DRY, both hooks share it), and the `serve_clients` line puts the handle on every backend, headless included, as the Notes require. Not blocking. The lead may want to list such wiring files in future briefs.
3. crates/compositor/tests/dmabuf.rs:137 (brief acceptance test 1, test strength): the memory-file buffer is always readable, so `Dmabuf::generate_blocker` returns `AlreadyReady` and the test never runs `hold_commit` for a readiness blocker. It passed before the implementation too (QUESTIONS.md, 2026-12-21 T-1163). The brief accepts this, and option B in that question would close the gap if the human picks it.

Notes from reading:
- `scripts/check` was green on a4aaf2b8 (tests 231 s, smoke 17 s). The acceptance test `dmabuf_window_is_shown_after_its_buffer_is_readable` ran and passed, and it is not ignored.
- The implementer's commit touches no test file.
- Every backend reaches `serve_clients`: headless through `compositor.rs:140`, DRM and winit through `backend_loop.rs:64`. The loop handle is therefore always present, and a GPU without syncobj eventfd support still gets the readiness blocker.
- Following Anvil, a commit with an acquire point is left to `wait_for_acquire_point`. A failed `generate_blocker` or `insert_source` adds no blocker, so the compositor thread never waits.
- Readiness sources are recorded in `SyncobjSources` under the client's id, so `release_syncobj_sources` removes them when that client disconnects.
