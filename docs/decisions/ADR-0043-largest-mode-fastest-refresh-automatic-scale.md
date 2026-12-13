# ADR-0043: Each screen starts at its largest mode and fastest refresh, with an automatic scale

Date: 2026-12-13 · Status: accepted (the human asked for it)

## Context
T-1041 lights each connector at the mode the monitor flags as preferred, or the largest when none
is flagged, at scale 1.0. A monitor's preferred mode is often 60 Hz although it can do 120 or
144 Hz, and at scale 1.0 a 2880 by 1620 laptop panel shows tiny text. The human asked for the
largest resolution, the fastest refresh the screen supports, 1280 by 720 when nothing is known,
and an automatic scale: 100 % at 1920 by 1080, 150 % at 2880 by 1620, and so on.

## Decision
- Mode: the largest resolution the connector lists (by pixel count); among modes of that
  resolution, the fastest refresh. The preferred flag only breaks ties. A connector that lists no
  modes gets 1280 by 720 at 60 Hz (CVT timing). If the kernel refuses the chosen mode in a test
  commit (link bandwidth, for example), the next mode in the same order is tried.
- Scale: `min(width / 1920, height / 1080)`, rounded to the nearest quarter (100 %, 125 %,
  150 %, 175 %, 200 % ...), at least 100 % and at most 300 %. 1920 by 1080 gives 100 %,
  2560 by 1440 gives 125 %, 2880 by 1620 gives 150 %, 3840 by 2160 gives 200 %, 3440 by 1440
  gives 125 %, 1366 by 768 gives 100 %.
- The configuration file can override both per output later (T-6010); this is the default.

## Consequences
`drm_modes.rs::preferred_mode_is_chosen_from_connector_modes` (T-1041) asserted that a flagged
1280 by 800 mode wins over larger ones; that case changes to the largest mode, and the test is
rewritten by T-1128's test author under this record. Until wp-fractional-scale lands (T-6008),
applications at 125 % or 150 % get `wl_output.scale` 2 and are drawn downscaled, so their text is
a little softer than at a whole scale; the shell draws at the exact scale. A TV that lists modes
larger than its panel would get one of those; T-6010's override covers that.

## Alternatives
Scale from the physical size in the EDID (dots per inch): better for large external monitors,
but EDID sizes are missing or wrong often enough (projectors, TVs, some docks) that it needs the
resolution rule as a fallback anyway; it can refine this rule later. Keep the preferred mode:
leaves high refresh monitors at 60 Hz.
