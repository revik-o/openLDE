# ADR-0035: Windows cast soft shadows, larger for the focused window

Date: 2026-12-09 · Status: accepted

## Context
On 2026-12-09 the human asked for shadows under windows and called them important. Windows are
drawn without any today.

## Decision
- Every toplevel window gets a soft shadow below and around it, in the style of macOS: the
  focused window's shadow is larger and darker than the others'. Shadow values are theme
  tokens per colour scheme (offset, blur radius, opacity, for focused and unfocused windows);
  first values: focused offset 0/16 px, blur 48 px, opacity 0.45 (dark scheme 0.60);
  unfocused offset 0/6 px, blur 24 px, opacity 0.22 (dark 0.35). The human tunes them at the
  M1 checklist.
- The shadow follows the window's rounded corners (ADR-0032) and sits directly beneath its
  window in the stacking order, so a lower window's content stays above its own shadow but
  below the shadows of windows above it.
- Server-side decorated windows always get the shadow. A client-side decorated window gets it
  only when its window geometry fills its whole surface; a window geometry inset from the
  surface means the client reserved margins for its own shadow, and drawing a second one would
  double it (GTK, libadwaita).
- Fullscreen and maximized windows have no shadow. Focus changes switch the shadow at once,
  without animation. During gestures the shadow moves and scales with its window.
- Drawing: the shadow is a nine-patch texture (a blurred rounded rectangle painted once with
  tiny-skia per scale and token set, cached) drawn as nine textured quads around the window.
  No blur runs per frame, and the GLES and pixman renderers draw it the same way. The
  window's damage includes its shadow, so moving a window leaves no trails.

## Consequences
A few textured quads per window per frame, and one cached texture per scale. Shell surfaces
(dock, Spotlight, menus) keep the shadows their designs in `app-refs/` give them.

## Alternatives
A blur shader per frame: costs GPU time every frame and needs a separate pixman path. Shadows
for every client-side window regardless of its margins: doubles GTK's own shadows.
