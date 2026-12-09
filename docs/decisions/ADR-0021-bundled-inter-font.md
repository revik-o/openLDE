# ADR-0021: The shell draws all text with the bundled Inter font

Date: 2026-12-05 · Status: superseded by ADR-0031

## Context
The design exports in `app-refs/` turn text into paths and name no font. Title bars, the dock,
the start menu and every popup need one, and snapshot tests need identical glyphs on every
machine, CI included. The human chose option A of Q-0016.

## Decision
The repository bundles Inter 4.1 (SIL OFL 1.1) as `assets/fonts/inter/Inter-Regular.ttf` and
`Inter-Medium.ttf`, each with a REUSE `.license` file; `LICENSES/OFL-1.1.txt` holds the licence.
`shell_interface` embeds both files and lays out text with cosmic-text over a font database
that holds only these two fonts, never the system's fonts, so a render is the same everywhere.
Glyphs Inter lacks are a later task (a fallback font, also bundled).

## Consequences
The binary grows by about 830 KB. Text sizes and weights become theme tokens. Snapshot tests
of text are deterministic. Users cannot pick the shell font until a settings task adds it.

## Alternatives
The system default sans-serif through fontconfig (Q-0016 option B): snapshots would differ from
what users see and between machines. A variable Inter file: one file, but weight selection
through variation axes adds work in cosmic-text for no gain at two weights.
