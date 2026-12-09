approve

follow-up:
1. crates/shell_interface/src/title_bar_painter.rs:109: the Minimize line is snapped to whole pixels by a fixed half pixel, which only suits an odd whole-pixel `button_glyph_stroke()`; a later stroke token of 2.0 would blur it again, and the line sits half a pixel right of the button centre. Derive the snap from the stroke width when the glyphs are replaced by the design's icons.
2. docs/roadmap/briefs/T-1100.md:23: acceptance test 2 still names `crates/compositor/tests/decorations.rs`; `tasks.json` already names `decoration_scheme.rs` (Q-0037), and Q-0037 in docs/state/QUESTIONS.md has no answer or lead note recording option A.
