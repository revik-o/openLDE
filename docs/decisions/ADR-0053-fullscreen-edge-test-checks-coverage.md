# ADR-0053: The fullscreen edge test checks coverage, not the exact colour of resampled pixels

Date: 2026-12-17 · Status: accepted (human, Q-0087 A)

## Context
T-1145 acceptance test 1 (`a_fullscreen_window_at_fractional_scale_covers_every_physical_column`)
expected the last physical column and row of a fullscreen window at scales 2.25 and 1.25 to be
exactly the window colour. The headless pixman renderer used by the tests blends the outermost
pixels of an upscaled buffer toward transparent black (at 2.25: 48,32,16 instead of 90,60,30;
at 1.25: 75 to 83 instead of 90). GLES, used on DRM and in nested mode, clamps to the edge and
does not blend. Before T-1145 the last column at 2.25 was pure black: uncovered.

## Decision
Test 1 asserts that no sampled last-column or last-row pixel is the black backdrop or the
background colour, instead of asserting the exact window colour. The drawing code adds no
compensation for pixman's edge blending. Tests that check exact colours keep using buffers
that pixman does not resample.

## Consequences
- The test still fails on the code before T-1145, where the column at 2.25 was black.
- A renderer that left a sliver of backdrop showing through would still fail; a slightly
  darker edge from resampling passes.
- If the tests move to a renderer without edge blending, the exact check can return through a
  new record.

## Alternatives
- Render the test client at native size through wp_viewporter so pixman never upscales: more
  test code and no coverage for integer-scale clients (Q-0087 B).
- Keep the exact expectation and leave T-1145 unmerged (Q-0087 C).
- Stretch with an overscan margin to hide the blend: rejected in T-1145 review round 1 because
  it resamples and crops 1:1 buffers and desynchronises hit testing.
