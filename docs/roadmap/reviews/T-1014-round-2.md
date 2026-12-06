changes required:

1. `crates/compositor/src/nested_backend.rs:208` breaks the fixed-output resize behavior agreed in Q-T1014-3. When a client window extends past the output edge and the user resizes the host window to a wider aspect ratio, the renderer clips to the host window bounds. In a Wayland host probe, a 1500 × 600 client drew 110 pixels into the right margin after a resize from 1280 × 800 to 800 × 400. Clip client rendering to the scaled bounds of `NESTED-1` so the margin shows the background.
