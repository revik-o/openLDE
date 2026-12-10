# ADR-0039: Test deadlines follow shared constants; the hung-publisher test allows 150 ms of scheduling

Date: 2026-12-10 · Status: accepted · Amends the acceptance tests of T-1015, T-1075 and T-1112

Later: since Q-0049 (2026-12-10) the publisher wait is 600 ms, so the withdrawal keeps at least
400 ms of the exit second; the 1150 ms test bound is unchanged.

## Context
Merges failed on tests that passed alone right after, while another task's agents built and tested
on the same machine (T-1111). The session tests and `window_timeouts.rs` each wrote their own
2 s or 2.5 s bound. `hung_publisher_still_leaves_the_withdrawal_time_to_finish` bounded the drop at
exactly one second, which the guard uses almost entirely: 800 ms for the publisher plus a 100 ms
withdrawal. 150 drops under two concurrent test suites took 915 to 921 ms.

## Decision
1. The session tests wait for `openlde` to exit for `EXIT_DEADLINE` of `end_to_end_testing`
   instead of their own 2 s constants.
2. `open_window_times_out_while_another_queue_is_blocked` expects the timeout within
   `OPEN_WINDOW_DEADLINE` plus 500 ms instead of within 2.5 s.
3. Each deadline is twice the maximum measured under load, rounded up, as recorded in
   `docs/research/exit-deadlines-under-load.md`.
4. The hung-publisher withdrawal test bounds the drop at 1150 ms. The product limit stays one
   second (T-1098) with at least 200 ms for the withdrawal (T-1112).

## Consequences
Widening a deadline is one change in `end_to_end_testing`, and a wait still returns as soon as its
condition holds. The withdrawal test still rejects a guard that gives the publisher a full second
and then adds 200 ms, but no longer one that overruns the second by less than 150 ms.

## Alternatives
A 1.5 s bound, as in `hung_publisher_delays_exit_at_most_one_second`: would accept the 1.2 s guard.
Keeping exactly one second: leaves about 80 ms for the scheduler on a loaded machine.
