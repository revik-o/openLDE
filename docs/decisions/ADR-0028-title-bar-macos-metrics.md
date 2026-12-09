# ADR-0028: Title bars use the macOS metrics: 28 px bar, 12 px buttons 20 px apart

Date: 2026-12-09 · Status: accepted, corner radius amended by ADR-0032 · Supersedes the sizes of Q-0010 A

## Context
Q-0010 A gave server-side title bars the UI kit's sizes: a 40 px bar with 24 px buttons whose
centres are 28 px apart. On 2026-12-09 the human found the bar too tall and asked for the
height and button sizes macOS uses, which they consider ideal for screens.

## Decision
- Bar height 28 px (the macOS standard title bar).
- Window buttons are 12 px circles with centres 20 px apart (an 8 px gap), vertically centred.
  The first centre stays half a bar height from the edge (14 px; macOS uses 13).
- Button glyphs shrink with the circle: 6 px, stroke 1.0 px.
- Unchanged: the buttons stay on the right and keep their current look and colours, the
  title stays Inter 13 px weight 500 (macOS also uses 13 pt), the corner radius stays 12 px.
- The token test (`crates/theme/tests/decoration_tokens.rs`), the compositor test constant
  `TITLE_BAR_HEIGHT` in `crates/compositor/tests/decorations.rs` and the approved title bar PNGs
  change with this record; every other assertion stays.

## Consequences
Windows gain 12 px of content height. The 12 px buttons are a small pointer target, as on
macOS; the hit area stays the circle. The approved snapshots are rendered again by a test
author and checked by the reviewer.

## Alternatives
Keep 40 px: the human rejected it. A 32 px bar with 16 px buttons (GNOME's compact sizes): not
what was asked.
