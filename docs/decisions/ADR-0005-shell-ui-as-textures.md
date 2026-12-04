# ADR-0005: Shell UI is painted into textures inside the compositor; iced is the default bet

Date: 2026-12-04 · Status: accepted

## Context
The plan keeps the dock and popups in the compositor process and leaves the painting technology to an M2 spike. See research/ui-toolkit.md.

## Decision
`shell_interface` paints each shell surface into a pixel buffer that the compositor uploads as a texture layer with its own damage tracking. The default is iced with its tiny-skia renderer. The M2 spike builds the dock with iced and with an own kit (taffy, cosmic-text, resvg, tiny-skia) and the winner is recorded in a new decision with measured memory, CPU per frame and click-to-popup time.

## Consequences
Until the spike decides, `shell_interface` exposes only toolkit-independent view models and painted buffers, so the loser can be removed cleanly.

## Alternatives
A separate layer-shell client: excluded by the monolith decision.
