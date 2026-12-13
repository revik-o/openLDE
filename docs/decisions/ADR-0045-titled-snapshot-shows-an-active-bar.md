# ADR-0045: The titled title bar snapshot shows an active bar

Date: 2026-12-13 · Status: accepted

## Context
`title_bar_text.rs::titled_bar_matches_approved_light_image` (T-1074) approves a bar with its
title in `text/primary` and its button glyphs in `icon/default`. T-1091 gives an active bar
`icon/strong` glyphs and an inactive bar a `text/secondary` title, so neither state paints that
image any more.

## Decision
`TitleBarLayout` carries the activation and is inactive unless `active(true)` is set. The test
builds an active layout, and `title_bar_titled_light.png` is rendered again with the glyphs in
`icon/strong`; only the 37 glyph pixels differ from the old image. The image was painted by the
current painter with the glyph token temporarily set to the `icon/strong` value. The test is
ignored until T-1091 is implemented (ADR-0019).

## Consequences
The untitled snapshots and `title_bar_pixels_follow_the_tokens` stay as they are, because they
paint inactive bars with `icon/default` glyphs. The titled snapshot does not run until the lead
enables it.

## Alternatives
Active by default: rejected, because both untitled snapshots and the token test would change.
A third look for a layout without an activation: rejected, because no window is ever in it.
