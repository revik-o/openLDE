---
name: report-what-the-user-can-run
description: Status updates must say what the human can actually run or see; tell them when the DE with its dock is runnable
metadata:
  node_type: memory
  type: feedback
  originSessionId: 61657d6b-b6d8-4774-b765-2a9254418f3d
  modified: 2026-12-10T12:45:00.000Z
---

Status updates must say plainly what the human can run or see today, not only how many tasks merged. On 2026-12-05 the human read "23 tasks merged" as "the DE can already be launched" and asked; it could not (`openlde --nested` printed "nothing to run yet").

**Why:** the human wants to try openLDE themself and judges progress by what runs on their screen.

**How to apply:** in every progress report, add one line on what is runnable (nothing yet / `scripts/run_nested` shows windows / login session works). Tell them unprompted when nested mode first works (T-1014), and when the DE with its dock is ready (M2: dock tasks T-2018 to T-2022, auto-hide T-2049/T-2050 per ADR-0022), which they asked to be told about.

On 2026-12-10 the human offered to do manual testing, touchpad gestures included, and asked to be told when the project is ready for it. Tell them unprompted at each such point:
- M1 is done: the real-hardware login session checklist (`manual-test-request` skill).
- The M3 gesture tasks have landed: T-3006, T-3012 and T-3036 (three- and four-finger swipes, show desktop).
- T-1064 is on main: openLDE can be chosen in the login screen (SDDM). On 2026-12-10 they were promised the install command as soon as it lands.
