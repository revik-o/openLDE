# Shell UI painting inside the compositor

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Can iced paint the dock and popups into pixel buffers inside the compositor process, and what
does the own-kit alternative need?

## Answer
Yes. iced 0.14 ships a software renderer, `iced_tiny_skia` 0.14.1, that paints into a pixel
buffer without a window; the compositor uploads that buffer as a texture. The own kit needs
taffy 0.16.1, cosmic-text 0.19.0, resvg 0.50.0 and tiny-skia 0.12.0. The M2 spike builds the
dock both ways and decides on memory, CPU per frame and click-to-popup time.

## Evidence
- iced 0.14.0 and iced_tiny_skia 0.14.1 on crates.io (`cargo info`, 2026-12-04).
- The plan cites the iced renderer source for windowless rendering
  ([iced renderer source](https://docs.iced.rs/src/iced_renderer/lib.rs.html)).
- cosmic-comp builds COSMIC's shell with iced on Smithay
  (https://github.com/pop-os/cosmic-comp), so the combination is used in production.

## Risks and unknowns
- Bridging iced's runtime to calloop is unverified until the spike.
- CPU painting cost grows with surface size; the sound popup covers about 400 by 1100 pixels in
  the exports, so damage tracking must keep repaints local.
- Text input and input methods in the start menu search must work in either option.

## Recommendation
Default bet iced, as the plan says, settled by the M2 spike tasks with measured numbers and a
decision record.
