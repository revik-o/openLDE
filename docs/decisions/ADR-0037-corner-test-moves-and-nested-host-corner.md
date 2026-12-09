# ADR-0037: The maximized-corner test moves to T-1029; the nested resize test allows the host's rounded corner

Date: 2026-12-10 · Status: accepted · Amends the acceptance tests of T-1104, T-1029 and T-1083

## Context
T-1104 (ADR-0032, 5 px corners) raised two questions the brief did not foresee.
- Q-0045: `window_corners.rs::maximized_window_corners_are_square` needs a maximized window, but
  the compositor cannot maximize yet; that is T-1029, which T-1104 does not depend on.
- Q-0044: `nested_resize.rs::window_stays_visible_after_the_host_window_shrinks` runs the nested
  compositor as a server-side decorated window of an openLDE test host. The host now rounds that
  window's bottom corners (ADR-0032), and after the shrink the probe window sits flush in one of
  them, so the mask takes 8 of its 120000 pixels. The test asked for every pixel.

## Decision
1. `maximized_window_corners_are_square` becomes an acceptance test of T-1029 (maximize), which
   now depends on T-1104. Its ignore marker names T-1029. T-1104 keeps the other two corner tests.
2. `window_stays_visible_after_the_host_window_shrinks` accepts the probe's pixel count minus what
   the host's corner mask covers in the corner the probe touches: from 400 × 300 − 8 to
   400 × 300 green pixels. Everything else in the test stays: the probe must be fully inside the
   shrunk host and unscaled.

## Consequences
Rounded corners land now, without waiting for maximize. The nested test still catches a probe
that is cut off or moved, which is what it is for; it no longer fails on the host's own corner.

## Alternatives
Make T-1104 wait for T-1029: delays a visible request of the human for a test about a feature
that does not exist yet. The nested backend asks its host for client-side decoration: the
nested window would lose its title bar on the host desktop.
