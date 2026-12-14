# ADR-0049: A cursor's frame callbacks come from the output under the pointer

Date: 2026-12-14 · Status: accepted

## Context
T-1132 makes a client cursor's `wl_surface.enter` and `leave` follow the physical pixels each
surface of the cursor tree is drawn on. Rounds 3 to 5 also chose the output that completes the
cursor's frame callbacks by the largest drawn area, and every round found another case where an
area rule is ambiguous: gaps between subsurfaces, subsurfaces stacked over the root, scale seams.
A frame callback only tells the client when drawing is useful; any output showing the cursor
gives a sensible pace.

## Decision
The cursor tree's frame callbacks and presentation feedback come from the output that contains
the pointer location (the hotspot), clamped to the layout like the pointer itself; the primary
output only when no output contains it. Output membership stays per surface in physical pixels.

## Consequences
The rule is deterministic, costs one lookup and matches niri and KWin. A cursor drawn mostly on a
neighbouring output is paced by the output under the pointer, which is where the user looks.
Presentation feedback for the cursor follows the same output. The T-1132 test
`the_gap_in_a_cursor_tree_does_not_choose_its_frame_callback_output` (pointer on TEST-2, root
drawn on TEST-1) is rewritten (Q-0079 A): presenting TEST-1 leaves the callback pending and
presenting TEST-2 completes it; the test is renamed to say the pointer's output paces the cursor.

## Alternatives
Area of the union of the drawn surfaces: rejected, more code for no visible gain. Sum of areas:
rejected in review round 5 (stacked subsurfaces count twice).
