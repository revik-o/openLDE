# ADR-0030: Spotlight: Alt+Space opens a centred search line at once, for applications and arithmetic

Date: 2026-12-09 · Status: accepted

## Context
On 2026-12-09 the human asked for a search like macOS Spotlight: Alt+Space shows a search line
in the centre of the screen immediately, without animation; it finds applications by name and
evaluates arithmetic such as `2*4`. The start menu (T-2025 to T-2030) already plans an
application index (T-2016), ranked search (T-2027) and a text field (T-2028).

## Decision
- Spotlight is its own shell surface, separate from the start menu, sharing the index, the
  ranking and the text field.
- Alt+Space toggles it; Escape, a click outside or launching closes it. No animation: it is
  drawn complete in the first frame after the key press, and the compositor schedules that
  frame at once. Budget: key press to presented frame under one frame period (16.7 ms at
  60 Hz), measured by the performance probe (T-1063).
- Nothing is loaded when it opens: the surface, its fonts and the application index are ready
  from session start, so opening only changes visibility.
- Results while typing: an arithmetic result first when the text is an expression
  (`+ - * / ^ %`, parentheses, decimals, unary minus), then up to eight applications from the
  T-2027 ranking. Enter launches the selected application, or copies the arithmetic result to
  the clipboard. Up and Down move the selection.
- It follows the colour scheme (ADR-0029: dark by default).

## Consequences
Alt+Space is reserved by openLDE. In nested mode a KDE host takes Alt+Space for KRunner, so the
manual check runs on the DRM session or with the host shortcut changed. Later work (files,
settings pages, unit conversion) can add result kinds without changing the surface.

## Alternatives
Put the search into the start menu only: the human asked for a separate, instant line.
Super+Space: taken by input method switching on many desktops (M6).
