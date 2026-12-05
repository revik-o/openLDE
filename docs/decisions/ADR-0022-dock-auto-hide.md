# ADR-0022: The dock hides itself and slides in when the pointer reaches the bottom edge

Date: 2026-12-05 · Status: accepted

## Context
The human asked in `docs/state/STEER.md` (2026-12-05) for a dock that is hidden by default and
appears, with a smooth animation, only when the pointer is moved to the bottom of the screen.
The plan and the M2 tasks assumed a dock that is always visible and reserves its height:
T-2023 shrinks the usable area by the dock, and T-2036 combines that reservation with the
exclusive zones of third-party bars.

## Decision
- The dock is hidden by default: it sits below the bottom edge of the primary output and
  reserves no space. Maximized windows use the full height minus exclusive zones of other
  layer surfaces; a revealed dock overlays them.
- It is revealed when the pointer touches the bottom edge of the primary output (a 2 px
  trigger strip, after 100 ms there, so a pointer passing by does not reveal it). It slides up
  over 200 ms with an ease-out curve and slides down over 200 ms with an ease-in curve.
- It hides 500 ms after the pointer leaves it, unless something holds it open: an open dock
  popup or item menu, the start menu, a drag over the dock, or keyboard focus in the dock.
  Opening the start menu with the keyboard reveals the dock too.
- Over a fullscreen window the bottom edge does not reveal the dock.
- The slide is a theme token pair (duration and curve). Reduced motion (M6 accessibility)
  shows and hides it without the slide.
- The visibility is a pure state machine in `shell_interface` (pointer position, holds and time
  in, slide offset out), so tests drive it without a compositor; the compositor feeds it and
  draws the dock at the offset.

## Consequences
T-2023 now asserts that the hidden dock reserves nothing, and T-2036 that only other layer
surfaces' exclusive zones shrink the usable area. T-2049 adds the state machine and T-2050 the
compositor wiring. Snapshot scenarios (T-2042) reveal the dock before capturing it. A setting
to keep the dock always visible is not planned; settings can add it later.

## Alternatives
Always visible, as planned: contradicts the human's direction. Intellihide (hide only when a
window overlaps the dock): more states and window geometry checks for behaviour the human did
not ask for. A separate dock process with a layer-shell surface: rejected by the plan's monolith
decision; the slide is cheaper inside the compositor's frame.
