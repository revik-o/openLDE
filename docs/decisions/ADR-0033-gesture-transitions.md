# ADR-0033: Gesture transitions follow the fingers as a share of the touchpad, and every gesture has a keyboard twin

Date: 2026-12-09 · Status: accepted, point 4 and the table amended by ADR-0036 · Refines the plan's M3 ("swipes follow your fingers 1:1")

## Context
On 2026-12-09 the human set the rules for touchpad gestures, the one place where openLDE
animates besides the dock slide the human asked for in ADR-0022:
- the animation follows the fingers: a slide over 50 % of the touchpad moves the transition
  50 %, a slide over 10 % moves it 10 %;
- every gesture has a keyboard shortcut for the same function;
- the keyboard shortcut may animate the same transition;
- the animations must be smooth.
The M3 tasks said "offset equals finger distance", which ties the motion to pointer speed
settings and screen size instead of the touchpad.

## Decision
1. Progress. A gesture's progress is the finger travel along its axis divided by the
   touchpad's size on that axis: `progress = travel_mm / touchpad_width_mm` (height for
   vertical gestures). Travel comes from libinput's unaccelerated gesture deltas, which are
   normalised to 1000 dpi (one unit is 0.0254 mm); the size from `libinput_device_get_size`.
   A touchpad that reports no size uses 100 mm by 65 mm. Pointer speed and acceleration
   settings never change gesture progress.
2. Direction. The content follows the fingers: moving three fingers left pulls the workspace
   on the right into view, as on macOS.
3. Release. When the fingers lift, the transition completes if progress is at least 0.5 or
   the fingers were moving towards completion faster than 0.25 touchpad widths per second
   over the last 100 ms; otherwise it returns. The remaining distance is animated by a
   critically damped spring that starts with the fingers' velocity, so the motion carries on
   at the speed the fingers had and never jumps. Fingers that touch again catch the running
   animation at its current progress.
4. Edges. Beyond the first or the last workspace the strip follows the fingers at a third of
   their travel and springs back on release, so the edge is felt rather than hit.
5. Keyboard twins. Every gesture's action has a default shortcut that plays the same
   transition from rest with the same spring, about 250 ms. A second press during the
   animation retargets it from where it is (two quick presses move two workspaces). The dock's
   overview button plays the same transition.
6. Smoothness. During a transition the compositor only moves and scales textures it already
   has: no client resize, no re-layout, no texture upload. Each frame takes the progress for
   its own presentation time, interpolated between the last two touchpad events, so a 60 Hz
   touchpad does not step on a 120 or 144 Hz screen. Direct scanout pauses during transitions.
   Budgets (T-3026): no dropped frame during a scripted swipe, and the touchpad event to the
   presented frame within one frame period plus the scanout.
7. Reduced motion (M6 accessibility) keeps the finger tracking, which is direct manipulation,
   and makes keyboard twins switch at once.

Default gestures and keyboard twins (bindings live in the configuration, T-3007):

| Gesture | Action | Keyboard twin |
| --- | --- | --- |
| Three fingers left or right | Next or previous workspace | Ctrl+Super+Right or Left |
| (keyboard only) | Move the focused window to the next or previous workspace | Ctrl+Super+Shift+Right or Left |
| Four fingers up | Open the overview | Ctrl+Super+Up |
| Four fingers down in the overview | Close the overview | Ctrl+Super+Down, Escape |
| Two-finger scroll, pinch, rotate; other swipes | Sent to the application (T-3021) | none needed |

## Consequences
Gesture feel no longer depends on the pointer speed setting or on the screen size; the same
swipe feels the same on every output. One shared transition model (progress, release spring,
keyboard twin, catch) serves every gesture, so the workspace switch and the overview cannot
drift apart. The virtual touchpad in the VM (T-1060) must declare its axis resolution so libinput
knows its size; scenarios can then assert "half the touchpad shows half a transition".

## Alternatives
Progress by screen pixels per finger pixel (niri's and the old M3 wording): couples the motion
to acceleration and screen size. A fixed easing curve on release: ignores the fingers' speed and
looks like a jump. Clamping at the edges: the strip stops dead, which feels like a bug.
