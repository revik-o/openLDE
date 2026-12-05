# ADR-0023: The supervisor's backoff-reset test configures a short stable-run window

Date: 2026-12-05 · Status: accepted

## Context
T-1077 added the acceptance test `long_panicking_poll_counts_toward_the_backoff_reset`. It
blocks a worker for 61 real seconds, because the supervisor's one-minute stable-run window is a
constant measured with `std::time::Instant`, so tokio's paused time cannot shorten it. Every
`scripts/check` run takes about a minute longer (T-1077 review round 1, follow-up 1).

## Decision
T-1081 makes the window a builder field of `ServicesRuntime` (default one minute) and changes
this acceptance test to configure 200 ms and block just past it. Its backoffs stay at 1 s and
2 s with the 1750 ms bound, so it takes about 2.5 s and keeps 750 ms of room for a busy
machine (Q-0022, B). What the test asserts stays the same; only its duration changes.

## Consequences
`scripts/check` gets almost a minute faster. The public interface gains one optional builder
field.

## Alternatives
An injected clock: more code for one test. Moving the test out of `scripts/check`: the
behaviour would go untested on every change.
