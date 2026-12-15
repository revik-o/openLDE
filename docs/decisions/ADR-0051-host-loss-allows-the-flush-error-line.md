# ADR-0051: The host-loss test allows the Wayland flush error as a seventh line

Date: 2026-12-15 · Status: accepted

## Context
`nested_session.rs::host_loss_leaves_no_burst_of_broken_pipe_errors` allows six `Broken pipe`
lines (ADR-0047: five `wayland_backend` records through the log bridge, one from
`winit_wayland::event_loop`). It failed three times on 2026-12-15 with seven. The seventh is
`Error trying to flush the wayland display: Broken pipe`, printed by
`calloop-wayland-source` with `eprintln!` because its optional `log` feature is off; it appears
only when the host goes away during a flush, so the count depends on timing.

## Decision
The session enables `calloop-wayland-source`'s `log` feature, so that line becomes a log record
through the bridge like the others, and the limit becomes seven: five `wayland_backend`, one
`winit`, one flush error. A second assertion requires every `Broken pipe` line to come from the
log subscriber (it carries a level), so no dependency writes raw lines to standard error.

## Consequences
The test is deterministic: the flush line is either absent or one bridged record. A real burst
(the bridge's limit broken, or a loop logging per event) still fails it.

## Alternatives
Count only repeats of one message: rejected, a different test than the accepted one. Silence
the flush error: rejected, it is the first sign the host went away.
