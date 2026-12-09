# ADR-0031: The shell draws text with bundled Noto Sans, the KDE Plasma default

Date: 2026-12-09 · Status: accepted · Supersedes ADR-0021

## Context
ADR-0021 bundled Inter (Q-0016 A). On 2026-12-09 the human asked for the font KDE uses. Plasma's
default UI font is Noto Sans, and on the human's machine fontconfig resolves `sans-serif` to it
(`fonts-noto-core`). Snapshots still need identical glyphs everywhere.

## Decision
The repository bundles Noto Sans Regular and Medium (SIL OFL 1.1, the same licence as Inter) as
`assets/fonts/noto-sans/NotoSans-Regular.ttf` and `NotoSans-Medium.ttf`, each with a REUSE
`.license` file, copied from the Debian `fonts-noto-core` package (upstream notofonts release).
`shell_interface` embeds them in place of Inter; the font database still holds only the bundled
fonts. Inter and its licence files are removed. Text tokens keep their sizes and weights
(title 13 px, weight 500).

## Consequences
The binary grows by about 190 KB over Inter. Every approved snapshot with text is rendered
again. A user setting for the font (follow the system font through fontconfig) stays a later
settings task. Noto Sans covers far more scripts than Inter, which also eases the fallback task.

## Alternatives
Read the system font at run time: snapshots would differ from what users see (Q-0016 B).
Keep Inter: not what the human asked for.
