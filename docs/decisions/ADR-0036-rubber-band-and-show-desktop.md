# ADR-0036: Touchpad gestures stretch past their end like rubber; four fingers down shows the desktop

Date: 2026-12-09 · Status: accepted · Amends ADR-0033 (points 4 and the gesture table)

## Context
On 2026-12-09 the human asked for rubber band behaviour on touchpads, as macOS has it: fingers
that move past the end of a transition, say to 105 %, show the transition at 105 %. The human
also chose "show desktop" on a four-finger swipe down from the normal view, with
Ctrl+Super+Down as its keyboard twin.

## Decision
- One gesture moves one step: one workspace sideways, or one level on the vertical axis
  desktop ↔ normal ↔ overview.
- Rubber band. Past the end of the step (progress above 1) or before its start (below 0, for
  example a swipe towards a workspace that does not exist), the shown progress follows the
  fingers exactly up to 10 % past the end (105 % shows 105 %), then stretches ever less and
  never passes 25 %: `shown = 0.10 + 0.15 * tanh((overshoot - 0.10) / 0.15)` beyond the knee,
  which joins the exact part without a kink. On release the spring of ADR-0033 point 3 brings
  it back to the end, starting with the fingers' velocity, so a fast flick stretches a little
  further before it settles. This replaces ADR-0033 point 4 ("a third of the travel").
- Keyboard twins never overshoot; rubber band is for touchpads only.
- Show desktop. Four fingers down from the normal view slide every window outward along the line
  from the output's centre through the window's centre until only a 40 px strip of it stays on
  screen (a window centred on the output moves right). The wallpaper and the dock stay. The
  desktop gets keyboard focus. It ends, with the same transition backwards, on four fingers up,
  Ctrl+Super+Up, Escape, a click on a window's visible strip (which also focuses it), or any
  window activation (dock, Alt+Tab, Spotlight, a launch).
- Keyboard twins on the vertical axis: Ctrl+Super+Up moves one level up (desktop → normal →
  overview), Ctrl+Super+Down one level down (overview → normal → desktop), Escape returns to
  normal.

## Consequences
The workspace edges and the ends of the overview and show-desktop transitions all use one
rubber band function in the shared transition model (T-3033). The overview and show desktop
share the vertical gesture and its twins.

## Alternatives
Resistance from the first pixel past the end (macOS scroll views): breaks "105 % shows 105 %".
No limit: a long swipe would drag the next-but-one workspace into view.
