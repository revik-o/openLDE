# ADR-0038: The no-shadow test for maximized and fullscreen windows moves to T-1033; the older render tests open windows that cast no shadow

Date: 2026-12-10 · Status: accepted · Amends the acceptance tests of T-1106, T-1033, T-1013 and T-1030

## Context
T-1106 (ADR-0035, window shadows) raised two questions its brief did not foresee.
- Q-0048: `window_shadows.rs::fullscreen_and_maximized_windows_have_no_shadow` needs a maximized
  and a fullscreen window, but maximize is T-1029 and fullscreen T-1033, neither a dependency of
  T-1106.
- Q-0047: `render_windows.rs::window_pixels_appear_at_its_position`,
  `upper_window_covers_lower_window` and `unchanged_frame_reports_no_damage` expect the plain
  background everywhere outside their windows. Their client-side windows' geometry fills the
  surface, so ADR-0035 gives them a shadow, and the background beside them darkens by one step.

## Decision
1. `fullscreen_and_maximized_windows_have_no_shadow` becomes an acceptance test of T-1033, which
   now depends on T-1106; its ignore marker names T-1033. `TestClient::request_fullscreen` in
   `end_to_end_testing` belongs to T-1106's files.
2. The three render tests open their windows with a window geometry inset from the surface, which
   by ADR-0035 means the client draws its own shadow margin, so openLDE casts none. Their
   assertions do not change. Shadows are tested by `window_shadows.rs`.

## Consequences
Shadows land now. The render tests keep testing position, stacking and damage without depending
on the shadow's look, so tuning the shadow tokens later cannot break them.

## Alternatives
T-1106 waits for maximize and fullscreen: delays a feature the human called important. The render
tests tolerate darker pixels near windows: weakens them for no gain.
