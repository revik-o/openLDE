# ADR-0042: T-1123 closes without a test, because flushing all clients cannot fail

Date: 2026-12-10 · Status: accepted · Amends the acceptance tests of T-1123

## Context
T-1101 changed `HeadlessState::flush_after_input` so a failed flush of the clients is logged,
not returned, and a Ctrl+Alt+F<n> press is never lost with it. T-1123 was to pin that with a
headless test in which a real client, closed or with a full socket, makes the flush fail, and
its brief asked the test author to stop and ask if no real client state could do that.

The test author traced the locked crates (Q-0057, filed as Q-T1123-1):
`DisplayHandle::flush_clients` in wayland-server 0.31.14 calls `Handle::flush(None)`, and in
wayland-backend 0.3.17 that loops over every client, discards each client's error
(`let _ = client.flush();`) and returns `Ok(())`; the C backend's `wl_display_flush_clients`
returns nothing either. The `Result` exists only because the same function flushes one client
with `Some(id)`. The round-1 reviewer confirmed it.

## Decision
1. T-1123 has no acceptance test. A test with a closed or stalled client would pass with T-1101's
   change reverted, so it would pin nothing.
2. No fault-injection switch is added to production code to reach the `Err` branch.
3. `flush_after_input` keeps logging instead of returning, as defence against a later
   wayland-backend that reports errors. The compositor's crate page says why the branch is not
   reached today.
4. T-1123's acceptance is that note on the crate page.

## Consequences
The terminal switch cannot be lost through the flush with today's wayland-backend at all, which
is stronger than the test would have shown. When wayland-backend is updated, the reviewer of
that update checks whether `flush(None)` still discards per-client errors.

## Alternatives
- A test that sends Ctrl+Alt+F2 with a broken client and checks the shortcut is returned
  (Q-0057 B): true, but it passes with or without T-1101's change.
- A crate-private seam that takes the flush result (Q-0057 C): production code shaped only for a
  test of a branch the library never takes.
