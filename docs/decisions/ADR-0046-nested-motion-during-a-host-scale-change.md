# ADR-0046: Pointer motion in flight during a host scale change may land once at the wrong place

Date: 2026-12-14 · Status: accepted

## Context
T-1087 makes the nested output follow the host's scale. Codex's review rounds 2 to 4 probed a
click that arrives while a Wayland host changes scale from 1× to 2×. winit-wayland scales pointer
positions to physical pixels when it reads them, but emits the window's resize before pointer
events it has already scaled. Smithay's `WinitMouseMovedEvent` then divides that physical
position by the window's new size. The event carries no record of the scale it was produced at,
so openLDE cannot tell a stale position from a fresh one: converting at delivery time (round 4)
and at dequeue time (round 3) both misplace that one event.

## Decision
T-1087 passes host events to the nested backend in the order winit delivers them. On each resize
the backend reads the host window's actual scale (`WinitGraphicsBackend::scale_factor`, not the
value Smithay attaches to the resize, which stays stale on X11 until winit reports a change) and
follows it; each input event is converted with the output scale in force when it is handled. A motion event already scaled at the old factor and delivered
after the resize may land once at the wrong position; the next motion event corrects it. Fixing
it needs the scale on the event, upstream in winit or Smithay, and is tracked as T-1135.

## Consequences
In `scripts/run_nested`, a click made in the same instant as moving the window to a monitor with
another scale can hit the wrong place once. The DRM backend is not affected. The review accepts
T-1087 with this limitation.

## Alternatives
Dropping pointer events for a short time after a scale change: rejected, it loses real clicks.
Patching winit in the workspace: rejected for T-1087, a dependency change of its own (T-1135).
