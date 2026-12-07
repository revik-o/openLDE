# ADR-0027: Tests that wait for a process to exit check once more after the deadline

Date: 2026-12-07 · Status: accepted

## Context
`crates/session/tests/backend_choice.rs` (`wait_for_exit`) and
`crates/session/tests/nested_startup.rs` (`poll_until`) poll a child process until a 2 s
deadline and report a miss as soon as the deadline has passed. Under the load of a parallel
`scripts/check`, T-1094 saw processes on this workstation freeze for up to 16 s. If the test
process itself freezes past the deadline, it reports a miss for a child that exited in time:
T-1094 found no miss in 2196 loaded runs of `openlde --headless`, while one `scripts/check`
had reported one (T-1093 review round 2, T-1094 review round 1).

## Decision
A test helper that waits for a child to exit polls until the deadline and then checks the
child exactly once more before it reports a miss. The child must still have exited by the
time of that check; the deadline, the exit code assertions and every other assertion stay as
they are. The helpers live once in `openlde_end_to_end_testing` together with the ADR-0026
runtime directory helper, which the compositor and session tests now each define.

## Consequences
A miss in these tests means the child really had not exited when the test looked, not that
the test was descheduled. A child that exits a little after the deadline while the test is
frozen can pass; the measured exit paths (T-1073, T-1093, T-1094) take well under 200 ms, so
this cannot hide a real regression of seconds.

## Alternatives
Raise the deadline: hides real regressions. Leave it: `scripts/check` stays flaky under load.
