# ADR-0052: The covering-window shadow test probes beside the buffer, inside the output

Date: 2026-12-15 · Status: accepted

## Context
`window_shadows.rs::fullscreen_and_maximized_windows_have_no_shadow` (T-1033 acceptance test 5,
written before maximize and fullscreen existed) reads the pixels 2 px below and right of the
window's frame and expects them to equal the output's far corner. A maximized or fullscreen
window's frame is the whole usable area or output, so both points lie outside the capture,
`pixel_at` returns `None`, and the test can never pass, whatever the compositor draws (Q-0085,
T-1033 review round 1 item 1).

## Decision
The test keeps its name and its claim: a floating window has a shadow, a covering window has
none. It probes where a wrongly drawn shadow would be visible inside the output: 2 px below and
right of the committed `WINDOW_WIDTH` by `WINDOW_HEIGHT` buffer (for the maximized case below
its title bar), and expects there the colour the compositor shows behind a covering window:
the background for a maximized window, the fullscreen backing fill for a fullscreen one.

## Consequences
The test can fail only when a shadow is drawn. It now depends on the buffer's placement inside
a covering frame (top left below the title bar when maximized, centred on the fill when
fullscreen), which the T-1033 brief defines.

## Alternatives
Check that no pixel of the frame has a shadow colour: rejected, shadow colours blend with the
background and the check would depend on the theme. Drop the test: rejected, tests only grow.
