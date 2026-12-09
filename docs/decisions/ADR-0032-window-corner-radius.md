# ADR-0032: Windows have 5 px rounded corners

Date: 2026-12-09 · Status: accepted · Amends ADR-0028

## Context
ADR-0028 kept the title bar's 12 px corner radius, and only the title bar's top corners are
rounded; the bottom corners of a server-side decorated window are square. On 2026-12-09 the
human asked for window corners of about 3 to 5 px.

## Decision
The `corner_radius` token becomes 5 px. A server-side decorated window has all four corners
rounded by 5 px: the title bar's top corners as now, and the window content's bottom corners
clipped by the renderer (headless pixman and GLES alike). Windows that draw their own
decorations keep the corners they draw. Maximized and fullscreen windows have square corners.

## Consequences
Clipping the content's bottom corners costs a little per frame for decorated windows only; it
must not break direct scanout, which only applies to fullscreen windows anyway. The value is one
token, so 3 px or another radius is a one-line change later.

## Alternatives
3 px: the human gave 3 to 5; 5 px stays visible at the macOS-sized 28 px bar. Round only the top:
the window would look half-finished.
