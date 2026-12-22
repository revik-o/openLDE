# ADR-0047: The host-loss test allows six Broken pipe lines once dependency errors are logged

Date: 2026-12-14 · Status: superseded by ADR-0051

## Context
`nested_session.rs::host_loss_leaves_no_burst_of_broken_pipe_errors` (T-1086) allowed one line
with `Broken pipe`, written when `wayland-backend` errors were dropped (Q-0072). T-1133 forwards
`log` records to the session log with at most five identical records per window, and `winit`
logs one dispatch error of its own through `tracing`. Losing the host therefore writes up to six
such lines, which is still no burst: T-1086 started from 1450.

## Decision
`MAXIMUM_BROKEN_PIPE_LINES` becomes 6 (Q-0077 A). The test still fails on a burst.

## Consequences
The test proves the rate limit as well as the host-loss exit. A change to the bridge's repeat
count needs this limit to follow.

## Alternatives
One repeat per window and a limit of 2: rejected, it cuts every dependency message to one a
second. Dropping `winit`'s event-loop target: rejected, it hides its other dispatch errors.
