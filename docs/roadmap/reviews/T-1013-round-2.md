changes required:

1. `crates/compositor/src/offscreen_output.rs:44` breaks the T-1013 `render_frame` requirement. Using the explicit 640 × 480 `HeadlessOutput` documented in T-1012 with the default advertised output places a 200 × 100 window at (860, 490). A capture taken after the window maps shows zero window pixels and reports no damage. Make placement and capture use compatible bounds for that builder configuration and add coverage for it.

follow-up:

1. `crates/compositor/src/window_registry.rs:107` reintroduces quadratic work under rule 5 when many windows are waiting for the first output. After batch placement, each newly placed window triggers a separate linear search through the window list to cache its origin.
