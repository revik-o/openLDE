# ADR-0026: Compositor tests bind their sockets in the runtime directory

Date: 2026-12-07 · Status: accepted

## Context
T-1073 measured `RunningCompositor::stop` under load (Q-0034). Every miss of the one-second
deadline in `compositor_stops_cleanly_when_asked` came from unlinking the Wayland socket under
`CARGO_TARGET_TMPDIR`, which is on the ext4 build disk: while other processes write and sync,
the unlink waits 87 to 615 ms for the filesystem journal, sometimes past the deadline. A
session's socket lives in `XDG_RUNTIME_DIR`, a tmpfs, where an unlink does not wait for a
journal. `/tmp` is also a tmpfs on the workstation but is nearly full.

## Decision
Compositor tests that start a compositor bind its socket in a fresh directory under
`XDG_RUNTIME_DIR` (falling back to the system temporary directory when it is unset), created
with `tempfile::Builder::tempdir_in` and removed when the test ends. The assertions and the
one-second deadline of `compositor_stops_cleanly_when_asked` stay as they are. The test author
of T-1073 moves `headless_startup.rs`; the other tests that use `CARGO_TARGET_TMPDIR` for a
runtime directory move when a task next touches them.

## Consequences
The stop test measures the compositor's stop, not the build disk. A test that leaks its
directory leaks it into the user's runtime directory, so the directory is always a `TempDir`
that removes itself.

## Alternatives
Accept rare misses while builds run in parallel (Q-0034 B): `scripts/check` stays flaky. Raise
the deadline (C): hides the cause and lets a real regression through.

## Amendment (2026-12-07, Q-0035)
T-1093 found the same journal wait in Mesa's shader cache under
`~/.cache/mesa_shader_cache_db`: a cache hit rewrites its index on the build disk, and a read
of it waited up to 9 s while a parallel build wrote, which made `openlde --nested` miss its
startup and exit deadlines. Every test that spawns `openlde --nested` sets
`MESA_SHADER_CACHE_DISABLE=true` on the child next to `LIBGL_ALWAYS_SOFTWARE=1`
(`crates/session/tests/nested_startup.rs`, `crates/end_to_end_testing/src/nested_session.rs`,
`crates/compositor/tests/nested_drop.rs`, `crates/compositor/tests/nested_resize_support/`).
A real session keeps its shader cache. Assertions and deadlines stay.
