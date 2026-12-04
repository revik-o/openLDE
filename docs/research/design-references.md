# Design references in app-refs/

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
What do the exports in `app-refs/` show, which milestone needs each, and what values can be
measured from them before the theme crate exists?

## Answer
22 PNG canvases, 11 states in light and dark, about 2018 by 1267 pixels each. Since
2026-12-04 the human also exported the Figma variables (`app-refs/json/Theme Light.json`,
`Theme Dark.json`, `Metrics.json`) and every canvas, the dock panel, the icon set and the UI kit
components as SVG (`app-refs/svg/`). The theme crate takes its tokens from the JSON files; the
pixel samples below remain only as a cross-check.

## Evidence

| Canvas (light and dark) | Shows | Milestone |
| --- | --- | --- |
| DE | Wallpaper, dock with start button, pinned and running apps (dot), tray, clock, overview button | M2 |
| DE with start menu | User, search, categories, application grid, power actions | M2 |
| DE when user clicked on application icon on task (when multiple windows) | Window picker overview with app header, focus ring and hint | M3 |
| DE with opened telegram window | A client window with openLDE title bar | M1, M4 |
| DE with opened sound menu | Output, input and per-application volume sliders, mute, audio settings | M5 |
| DE with bluetooth menu | Bluetooth devices | M5 |
| DE with WI-FI menu | Networks | M5 |
| DE with battery menu | Battery and power profiles | M5 |
| DE with date and time menu | Calendar | M5 |
| DE with opened multimedia menu | Media controls | M5 |
| DE when opened context menu | Desktop context menu with submenu | M5 |

Colours measured with `magick <file> -format "%[hex:p{x,y}]" info:` (approximate, PNG export):

| Element | Light | Dark |
| --- | --- | --- |
| Wallpaper background | #FFFFFF | #0D121C |
| Dock bar | #EDF0F5 | #1E232B |
| Start menu body / header | #F6F8FC / #EBEFF6 | |
| Selected category | #DEE8F8 | |
| Popup background | | #171A22 |
| Accent (selection, focus ring, slider fill) | #1F86D1 | #3DA5EB |
| Slider track | | #41444A |
| Overview backdrop | #A2A4A6 | |

The dock is a floating bar about 52 pixels high with rounded corners at the bottom edge; the
start menu is a rounded panel anchored above the dock's left end.

## Variables in app-refs/json

30 colour variables per scheme, named `surface/*`, `text/*`, `icon/*`, `border/*`, `accent/*`,
`control/*`, `status/*` and `dock/*`, several with alpha (for example `surface/popover` at 0.78,
so popups are translucent), and 11 metrics: `radius/sm` 8, `md` 12, `lg` 16, `xl` 20, `full`
999 and `space/2xs` 2, `xs` 4, `sm` 8, `md` 12, `lg` 16, `xl` 24. Text styles and sizes such as
the dock height are not variables; they come from `app-refs/svg/UI Kit/Components.svg` and
`app-refs/svg/Dock panel.svg`.

## Risks and unknowns
- Blur behind translucent popovers is visible in the canvases but not a variable; the M2 theme
  tasks decide how to render it.
- Icons for third-party apps are trademarks; openLDE uses the icon theme at runtime instead.

## Recommendation
The M2 theme tasks start from these values, replace them with exported variables when the human
provides them, and keep one token set per scheme.
