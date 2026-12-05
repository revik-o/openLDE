# ADR-0025: Exercise Rust's default panic hook in the crash-report timing test

Date: 2026-12-05 · Status: accepted

## Context

T-1080 requires the second panic's hook to finish within 50 ms while the crash-report writer
resolves an earlier backtrace. The test replaced Rust's default hook with a no-op and used an
empty report directory to infer overlap. The default hook uses the same standard-library
lock for its diagnostics, including when `RUST_BACKTRACE` is unset.

## Decision

Run the case in a child process that starts with Rust's default hook and both backtrace
environment variables unset. Keep the time limit and require both reports. Read the report
for the second panic and require the skipped-backtrace message, which the hook records when
the symbol-resolution gate denies entry. The lead assignment authorized editing the test
where the review finding is about its coverage.

Keep Q-0024's standard-library approach. The installed hook holds the gate across both
backtrace capture and the previous hook when it can acquire the gate immediately. During
symbol resolution, it queues the report with the available details.

## Consequences

The test exercises the hook used by a normal session. The skipped-backtrace message makes a
missed overlap fail the test. During overlapping panics the previous hook's diagnostics are
skipped and the later panic is recorded through the report writer.

## Alternatives

A no-op previous hook hides the wait in Rust's default hook. An empty report directory can
also occur before symbol resolution starts or after it finishes.
