# ADR-0041: Shaking the pointer makes it grow so it can be found; Ctrl+Super tapped alone does the same

Date: 2026-12-10 · Status: accepted

## Context
On 2026-12-10 the human asked for macOS's "shake to locate": when the mouse or a finger on the
touchpad is shaken fast, the pointer grows so it is easy to see, then returns to its normal size.
Every gesture in openLDE has a keyboard twin (ADR-0033). KDE's "track mouse" effect is triggered
by holding Ctrl+Meta, so that pair is already known to KDE users as "find the pointer".

## Decision
1. Detection works on the pointer motion as drawn on screen: logical pixels after pointer
   acceleration, from a mouse and a touchpad alike. The motion is split into runs along its
   dominant axis. A run counts when it covers at least 30 logical pixels. A reversal is a counted
   run followed by one in the opposite direction.
2. A shake starts with 4 reversals within 800 ms at an average speed of at least 1200 logical
   pixels per second. While it lasts, the target size is 2× the normal size, plus 0.5× for each
   further reversal, at most 4×.
3. The shake ends when no reversal has come for 250 ms. The target size then returns to 1×.
4. The drawn size follows the target with a critically damped spring of about 120 ms. Growing
   and shrinking are smooth, and the cursor is back to normal about 400 ms after the shake ends.
5. While enlarged, the theme's default arrow is drawn, whatever cursor a client has set, as
   macOS does. It comes from the theme's smallest image that is at least the drawn size, falling
   back to the largest image with linear filtering, so it stays sharp. The hot spot is scaled
   with it, so the arrow's tip stays exactly at the pointer. At 1× the client's cursor returns.
6. Keyboard twin: pressing Ctrl+Super and releasing both with no other key in between plays a
   pulse: it grows to 3× and returns, about 1 s in all. Ctrl+Super with another key, such as
   Ctrl+Super+Left, is a chord as before and plays nothing.
7. Shake detection is on by default. The configuration key `pointer.shake_to_find = false`
   (T-2004's file) turns it off; the keyboard twin still works, because it is an explicit
   request. The Settings app gets the same switch on its pointer and touchpad page.
8. Cost: the detector keeps a fixed ring of recent runs, does no allocation and spends under
   1 µs per motion event. Frames are scheduled only while the drawn size changes. Damage covers
   only the old and new cursor rectangles. While the enlarged arrow is bigger than the hardware
   cursor plane allows, the cursor is composited, as it already is when no plane is free.

## Consequences
A lost pointer is found with one shake or one key tap. The tasks are T-3037 (detector), T-3038
(drawing), T-3039 (keyboard twin and configuration switch) and T-3040 (virtual machine scenario).
The thresholds are first values to be tuned by the human on real hardware; a change to them is a
new decision record.

## Alternatives
- Enlarge the client's own cursor instead of the arrow: a text beam or a custom cursor scaled
  4× is harder to read and to find, and a client cursor surface may be large already.
- A circle or spotlight around the pointer, as KDE and GNOME draw it: not what the human asked
  for.
- Tapping Ctrl alone, as GNOME does: Ctrl alone is pressed and released constantly, so it would
  fire by accident.
