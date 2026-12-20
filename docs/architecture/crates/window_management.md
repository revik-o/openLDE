# Crate `window_management` (`openlde_window_management`)

Pure window management logic: floating windows, focus order, workspaces and the overview layout. No Smithay types in its public interface, so it is fully unit testable.

## Responsibilities

- Window placement, move and resize, maximize and minimize state, focus stack.
- Workspaces and the workspace strip offset that follows a gesture 1:1.
- Overview layout: arranging all windows of an application or workspace like the canvas in app-refs.

## Window list

`WindowList` is the one model of all windows, read by the compositor, the dock and the overview. The compositor chooses each `WindowIdentifier`; the list knows nothing about surfaces.

`WindowRecord` carries the identifier, title, application identifier and `WindowState`. Events from the compositor update this model through `add`, `remove`, `raise`, `rename` and `set_state`; consumers read records in bottom-to-top order or ask for the topmost record. Stacking order is kept separate from visibility and state policy.

- The list holds each identifier at most once and keeps the records in stacking order, bottom first.
- `add` puts a record on top. A record with an identifier already in the list replaces the old one, keeping its parent link and keeping its descendants above it.
- `raise` moves a window to the top; `set_state` changes the state and leaves the order alone.
- `rename` replaces the title and application identifier of a record in place, leaving the order, focus, state, geometry and parent alone.
- `raise`, `rename` and `set_state` return `false` for an unknown identifier, and `remove` returns `None`.
- A new record is `WindowState::Normal` unless the builder sets `state`.
- Stacking order and state are independent: `topmost` can return a minimized window, so a caller that wants the topmost visible one filters `bottom_to_top` by `state`.

`WindowList` stores a floating rectangle separately from the maximized
rectangle. Maximizing against another usable area and applying geometry
updates while maximized preserve the floating rectangle. Restoring or
setting the state to Normal clears the maximized rectangle. Maximizing
an unplaced window succeeds and restoring it leaves the geometry unset.

`WindowList::fullscreen(identifier, output_area)` (T-1033) sets `WindowState::Fullscreen` and stores `output_area` as a third rectangle that wins over the maximized and floating ones, so the earlier state is never copied: a window that was maximized still holds its maximized rectangle, one that was floating still holds its floating frame. `restore` on a fullscreen window drops the fullscreen rectangle and returns the window to `Maximized` when it holds a maximized rectangle, otherwise to `Normal`, and returns the geometry of that state. `set_geometry` while fullscreen changes only the fullscreen rectangle. Setting any state other than `Fullscreen` or `Minimized` clears it and the saved fullscreen place, including when no output is available on exit. The output area is the whole output, not its usable area; callers pick it.

For fullscreen, `remember_fullscreen_outputs` records the selected output name and the name, original area and floating frame of the return output. Later fullscreen requests change only the selected name. `fullscreen_outputs` reads both names; `restore_fullscreen_place` resolves the saved return frame against the current area and refits a maximized frame to the current usable area. Its third value says whether the saved return output is connected; when it is not, the saved place stays until `restore` leaves fullscreen, which then gives the window a `ReturnPlace` for that output name (the floating offset inside the saved return area, and whether it was maximized) so it goes back there when that output is plugged in again (T-1147). `keep_fullscreen_return` marks the same later return when no output is connected at all, so there is no area to resolve against (T-1154). The place is read there because the registry forgets the ordinary return place just before `restore`. The saved placement is independent of the ordinary hotplug return place, so both outputs can disappear and return in either order.

`WindowList::focus` selects a visible window for keyboard input and raises it.
The list keeps focus on the same identifier when a visible record is replaced.
Removing or minimizing the focused window selects the topmost visible window,
if one remains. Applications can still change stacking with `raise`.

`WindowList::set_parent` links a dialog to an existing parent window and rejects
missing identifiers or relationships that would form a cycle; `parent_of`
returns the current parent. When a linked dialog sits below its parent,
`set_parent` moves the dialog and its descendants directly above the parent's
subtree in their previous bottom-to-top order. Raising, focusing or replacing a
window moves that window and its descendants, preserving the descendants'
previous bottom-to-top order, to the top of the stack. Removing a parent leaves
its dialogs in the list without a parent.

## Floating placement

Placement shrinks the requested size to the usable area and starts at its centre.
Occupied top-left corners advance down and right by the cascade step. An out-of-bounds step
wraps to the usable area's origin. If the cascade repeats or every candidate is occupied, the
window uses the centred position. Negative sizes and cascade steps are treated as zero.

`WindowList::place_waiting` indexes occupied origins once per batch and updates the index
after each placement. It visits unplaced records from bottom to top and uses the size supplied
by the caller for each identifier. A record whose size is unavailable waits for a later pass.

## Dialog placement

`DialogPlacement::centred` shrinks negative or oversized requested dimensions to the usable area, centres the dialog on its parent rectangle, and clamps the top-left origin so the dialog stays completely inside the usable area.

## Output layout

`OutputLayout` is the one model of the connected outputs, in logical coordinates. The compositor chooses each `OutputIdentifier`; the layout knows nothing about Smithay outputs.

- Outputs sit side by side from `x = 0`, all at `y = 0`, in connection order.
- A logical dimension is the pixel dimension divided by the scale, rounded to the nearest whole logical pixel.
- `connect` ignores a record, leaving the layout intact, when the scale is not finite and positive, a logical dimension rounds to zero or does not fit `i32`, or the total width would exceed `i32::MAX`.
- Connecting a known identifier updates its record in place and keeps its position in the order and its reserved edges.
- `disconnect` returns the record and closes the gap. Its reserved edges are forgotten.
- `output_at` treats outputs as half-open rectangles, so a point on a shared edge belongs to the output on its right. A point outside every output, including a non-finite one, has no output.
- `reserve` replaces the reserved edges of one output; a caller with several bars adds them up first. An unknown identifier is ignored.
- `usable_area` is the logical geometry minus the reserved edges. `left` and `top` apply first, then `right` and `bottom`, each clamped to what remains, so the area can be empty but never negative.
- Reserved edges do not affect `logical_geometry` or `output_at`.

## Output removal

`WindowList::follow_output_removal` (T-1044) moves windows after an output went away. `OutputRemoval` holds the removed output's area, the destination (a usable area) and, for each output that changed place, its area before and after.

- A window whose centre was in `removed` moves to the destination, keeping its offset from the removed area's top left corner, and is then pushed wholly inside. Along an axis where it is larger than the destination it starts at the destination's edge. Its size never changes.
- A window whose centre was in a shifted output's old area moves by that output's offset.
- A maximized window on the removed output takes the destination as its maximized geometry. Its floating geometry, which it restores to, follows the two rules above on its own.
- A fullscreen window takes the destination as its fullscreen rectangle in the same way; the caller then replaces it with the full area of the output that holds the window (T-1033). The floating and maximized rectangles of a fullscreen window follow their own rules.
- Only windows whose current geometry changed are returned. Stacking order, focus and window state stay; a window without geometry is skipped.

## Output return

`WindowList::follow_output_move` (T-1143) is for an output that only changed place, after a neighbour changed its mode. It takes the windows the caller found on that output and its area before and after, and applies the same shift as a removal does to the windows of a shifted output, to a maximized or fullscreen window's filled area and to its floating frame alike. It records no return place and returns the windows whose geometry changed. `Rectangle::translated` is that shift by itself, the offset between the origins of two areas; it is public so that the compositor can move the frames of a pending resize the same way.

`WindowList::follow_output_return` (T-1139) brings windows back to an output that is connected again. Outputs are matched by name, so `OutputRemoval::removed_output` and `OutputReturn::output` hold the same connector name.

- `follow_output_removal` gives a return place to every window it moves off `removed`, even when its geometry stays: a window whose centre was in `removed`, and a window whose frame overlapped `removed` and overlaps no remaining output (the after areas in `shifted`), which the caller brings back. A fullscreen window also gets one when a rectangle hidden behind the fullscreen one is lost: its maximized rectangle was centred in `removed`, or its floating frame is displaced, even though the fullscreen frame is on a remaining output. The place is recorded before any move and holds the output name, the offset of its floating frame from that area's top left corner and whether it was maximized. The offset is recorded only when the removal displaces the floating frame itself: a window that floats on a remaining output and is fullscreen on the removed one keeps its floating frame when that output returns. A window holds at most one place. It keeps the first one, so a window displaced twice still returns to where the user last put it.
- A returning window takes its floating frame at the remembered offset from the new area's origin. That place is kept exactly while the frame overlaps the area, also when it hangs over an edge or the area's size changed (Q-0081, option B). A frame that would miss the area altogether is fitted inside it. Both use the current size, because a client may have resized itself since the removal.
- A window remembered as maximized is maximized to `usable_area`, and one remembered as fullscreen covers `area`. Each flag is recorded only when that rectangle lay on the removed output, so a window maximized on one monitor and fullscreen on another returns to fullscreen on the reconnected one and keeps its maximized place on the first. A minimized one stays minimized.
- The places of that output are forgotten, places of other outputs stay, and only windows whose current geometry changed are returned. Stacking order and focus stay.
- `forget_return_place` drops the place of one window; callers use it for every change the user makes. `set_geometry`, `maximize` and `restore` keep the place, because following outputs uses them too. Replacing a record with `add` keeps it, and `remove` drops it with the record.

## Automatic scale

`automatic_scale(pixel_width, pixel_height)` is the scale a screen starts at (ADR-0043): `min(long / 1920, short / 1080)` of the sorted sides, rounded to the nearest 0.25 and clamped to 1.0 to 3.0. Sorting the sides gives a rotated panel the same scale as an upright one. So 1920 by 1080 stays at 1.0, 2880 by 1620 gets 1.5 and 3840 by 2160 gets 2.0. It uses pixels only, not the physical size of the panel. Overrides from the configuration are T-6010.

## Boundaries

- May depend on: `openlde_configuration`. The graph is enforced from `tools/code_style_check/allowed_dependencies.toml`.
- Built in: M1 (floating windows), M3 (workspaces, overview).

## Show desktop layout

`show_desktop_layout(output, windows, progress)` is the pure geometry of the show-desktop gesture (ADR-0036). Every window moves along the ray from the output centre through its own centre (a window centred exactly moves right) until the narrower side of its overlap with the output is a 40 px strip. The shift is linear in `progress`, sizes never change and the order of the input is kept.

## Swipe transition

`SwipeTransition` is the one pure model behind every touchpad gesture and its keyboard twin (ADR-0033, ADR-0036, T-3033). It knows no Smithay type and reads no clock: every call takes the time as a `Duration` from any fixed origin. Progress is measured in steps: 0 is the start of a step and 1 its end, and `travel_share(travel_millimetres, touchpad_millimetres)` turns finger travel into the share of the touchpad that `travel` adds, so half the touchpad is half a step whatever the pointer speed or screen.

- `begin` puts the fingers down. A running animation is caught at its current position, without a jump. From rest at step n a gesture may move one step either way (reachable targets n-1, n and n+1); caught between n and n+1 it may reach n or n+1. One gesture never moves more than one step.
- `travel` adds a share. `shown(now)` is the progress to draw for a frame presented at `now`, interpolated linearly between the last two events and held outside them, so a 60 Hz touchpad does not step on a faster screen. The last 32 events are kept in a fixed array; the model never allocates.
- Rubber band: past either end of the reachable range, progress is shown exactly up to 0.10 beyond it and then as `0.10 + 0.15 * tanh((overshoot - 0.10) / 0.15)`, which joins without a kink and never passes 0.25.
- `release` follows the finger velocity over the last 100 ms when it is a flick (0.25 touchpad widths per second or more): forward goes to the next step boundary above the position, backward to the one below, so a flick back toward the start returns even past half a step. A slower release goes to the nearest step boundary, so past half a step it completes. The target is clamped to the reachable range. The remaining distance is a critically damped spring (angular frequency 26 rad/s, about 250 ms) that starts at the shown position with the finger velocity scaled by the slope of the rubber band, so the motion carries on at the speed the fingers had and a flick past the end stretches a little further before it settles.
- `step_forward` and `step_backward` are the keyboard twins: the same spring from rest towards one step further. A press during an animation retargets the target by one more step from the current position and velocity, so two quick presses move two steps, and a critically damped spring from rest never overshoots. Presses are ignored while fingers are down.
- `is_at_rest` tells the compositor when it can stop scheduling frames.

The pieces are `Spring` (analytic critically damped solution), `SwipeDrag` (samples, interpolation, release decision), `SwipeSample` and the rubber band functions, all crate private.

## Public interface

Generated by `cargo run -q -p code_style_check -- --print-interface window_management`; `scripts/check` fails when it no longer matches the code.

```public-interface
automatic_scale.rs: fn automatic_scale(pixel_width: u32, pixel_height: u32) -> f64
dialog_placement.rs: impl DialogPlacement: fn centred(parent_geometry: Rectangle, size:(i32, i32), usable_area: Rectangle,) -> Rectangle
dialog_placement.rs: struct DialogPlacement
fullscreen_place.rs: impl WindowList: fn fullscreen_outputs(&self, identifier: WindowIdentifier) -> Option<(&str, &str)>
fullscreen_place.rs: impl WindowList: fn keep_fullscreen_return(&mut self, identifier: WindowIdentifier)
fullscreen_place.rs: impl WindowList: fn remember_fullscreen_outputs(&mut self, identifier: WindowIdentifier,(output, return_output, return_area):(String, String, Rectangle),)
fullscreen_place.rs: impl WindowList: fn restore_fullscreen_place(&mut self, identifier: WindowIdentifier,(area, usable_area, return_present):(Rectangle, Rectangle, bool),)
lib.rs: use automatic_scale::automatic_scale
lib.rs: use dialog_placement::DialogPlacement
lib.rs: use output_identifier::OutputIdentifier
lib.rs: use output_layout::OutputLayout
lib.rs: use output_record::OutputRecord
lib.rs: use output_removal::OutputRemoval
lib.rs: use output_return::OutputReturn
lib.rs: use placement::Placement
lib.rs: use rectangle::Rectangle
lib.rs: use reserved_edges::ReservedEdges
lib.rs: use show_desktop_layout::show_desktop_layout
lib.rs: use size::Size
lib.rs: use swipe_transition::SwipeTransition
lib.rs: use travel_share::travel_share
lib.rs: use window_identifier::WindowIdentifier
lib.rs: use window_list::WindowList
lib.rs: use window_record::WindowRecord
lib.rs: use window_state::WindowState
output_identifier.rs: impl OutputIdentifier: fn new(identifier: u64) -> Self
output_identifier.rs: struct OutputIdentifier
output_layout.rs: impl OutputLayout: fn connect(&mut self, record: OutputRecord)
output_layout.rs: impl OutputLayout: fn disconnect(&mut self, identifier: OutputIdentifier) -> Option<OutputRecord>
output_layout.rs: impl OutputLayout: fn logical_geometry(&self, identifier: OutputIdentifier) -> Option<Rectangle>
output_layout.rs: impl OutputLayout: fn output_at(&self, horizontal: f64, vertical: f64) -> Option<OutputIdentifier>
output_layout.rs: impl OutputLayout: fn reserve(&mut self, identifier: OutputIdentifier, edges: ReservedEdges)
output_layout.rs: impl OutputLayout: fn usable_area(&self, identifier: OutputIdentifier) -> Option<Rectangle>
output_layout.rs: struct OutputLayout
output_record.rs: struct OutputRecord
output_record.rs: struct OutputRecord.identifier: OutputIdentifier
output_record.rs: struct OutputRecord.name: String
output_record.rs: struct OutputRecord.pixel_height: u32
output_record.rs: struct OutputRecord.pixel_width: u32
output_record.rs: struct OutputRecord.refresh_millihertz: u32
output_record.rs: struct OutputRecord.scale: f64
output_removal.rs: impl WindowList: fn follow_output_move(&mut self, held: &[WindowIdentifier], shift:(Rectangle, Rectangle),) -> Vec<(WindowIdentifier, Rectangle)>
output_removal.rs: impl WindowList: fn follow_output_removal(&mut self, change: OutputRemoval,) -> Vec<(WindowIdentifier, Rectangle)>
output_removal.rs: struct OutputRemoval
output_removal.rs: struct OutputRemoval.destination: Rectangle
output_removal.rs: struct OutputRemoval.removed: Rectangle
output_removal.rs: struct OutputRemoval.removed_output: String
output_removal.rs: struct OutputRemoval.shifted: Vec<(Rectangle, Rectangle)>
output_return.rs: impl WindowList: fn follow_output_return(&mut self, change: OutputReturn,) -> Vec<(WindowIdentifier, Rectangle)>
output_return.rs: impl WindowList: fn forget_return_place(&mut self, identifier: WindowIdentifier)
output_return.rs: struct OutputReturn
output_return.rs: struct OutputReturn.area: Rectangle
output_return.rs: struct OutputReturn.output: String
output_return.rs: struct OutputReturn.usable_area: Rectangle
placement.rs: impl Placement: fn place(&self, requested_size: Size, existing_geometries: &[Rectangle]) -> Rectangle
placement.rs: struct Placement
rectangle.rs: impl Rectangle: fn translated(self,(origin, target):(Self, Self)) -> Self
rectangle.rs: struct Rectangle
rectangle.rs: struct Rectangle.height: i32
rectangle.rs: struct Rectangle.width: i32
rectangle.rs: struct Rectangle.x: i32
rectangle.rs: struct Rectangle.y: i32
reserved_edges.rs: struct ReservedEdges
reserved_edges.rs: struct ReservedEdges.bottom: u32
reserved_edges.rs: struct ReservedEdges.left: u32
reserved_edges.rs: struct ReservedEdges.right: u32
reserved_edges.rs: struct ReservedEdges.top: u32
show_desktop_layout.rs: fn show_desktop_layout(output: Rectangle, windows: &[Rectangle], progress: f64,) -> Vec<Rectangle>
size.rs: impl Size: fn new(width: i32, height: i32) -> Self
size.rs: struct Size
size.rs: struct Size.height: i32
size.rs: struct Size.width: i32
swipe_transition.rs: impl SwipeTransition: fn begin(&mut self, now: Duration)
swipe_transition.rs: impl SwipeTransition: fn is_at_rest(&self, now: Duration) -> bool
swipe_transition.rs: impl SwipeTransition: fn release(&mut self, now: Duration)
swipe_transition.rs: impl SwipeTransition: fn shown(&self, now: Duration) -> f64
swipe_transition.rs: impl SwipeTransition: fn step_backward(&mut self, now: Duration)
swipe_transition.rs: impl SwipeTransition: fn step_forward(&mut self, now: Duration)
swipe_transition.rs: impl SwipeTransition: fn travel(&mut self, share: f64, now: Duration)
swipe_transition.rs: struct SwipeTransition
travel_share.rs: fn travel_share(travel_millimetres: f64, touchpad_millimetres: f64) -> f64
window_identifier.rs: impl WindowIdentifier: fn new(identifier: u64) -> Self
window_identifier.rs: struct WindowIdentifier
window_list.rs: impl WindowList: fn add(&mut self, record: WindowRecord)
window_list.rs: impl WindowList: fn bottom_to_top(&self) -> impl Iterator<Item = &WindowRecord>
window_list.rs: impl WindowList: fn focus(&mut self, identifier: WindowIdentifier) -> bool
window_list.rs: impl WindowList: fn focused(&self) -> Option<WindowIdentifier>
window_list.rs: impl WindowList: fn fullscreen(&mut self, identifier: WindowIdentifier, output_area: Rectangle,) -> Option<Rectangle>
window_list.rs: impl WindowList: fn geometry(&self, identifier: WindowIdentifier) -> Option<Rectangle>
window_list.rs: impl WindowList: fn maximize(&mut self, identifier: WindowIdentifier, usable_area: Rectangle,) -> Option<Rectangle>
window_list.rs: impl WindowList: fn parent_of(&self, identifier: WindowIdentifier) -> Option<WindowIdentifier>
window_list.rs: impl WindowList: fn place_waiting(&mut self, placement: &Placement, mut requested_size: impl FnMut(WindowIdentifier) -> Option<Size>,)
window_list.rs: impl WindowList: fn raise(&mut self, identifier: WindowIdentifier) -> bool
window_list.rs: impl WindowList: fn remove(&mut self, identifier: WindowIdentifier) -> Option<WindowRecord>
window_list.rs: impl WindowList: fn rename(&mut self, identifier: WindowIdentifier,(title, application_identifier):(String, String),) -> bool
window_list.rs: impl WindowList: fn restore(&mut self, identifier: WindowIdentifier) -> Option<Rectangle>
window_list.rs: impl WindowList: fn set_geometry(&mut self, identifier: WindowIdentifier, geometry: Rectangle) -> bool
window_list.rs: impl WindowList: fn set_parent(&mut self, child: WindowIdentifier, parent: WindowIdentifier) -> bool
window_list.rs: impl WindowList: fn set_state(&mut self, identifier: WindowIdentifier, state: WindowState) -> bool
window_list.rs: impl WindowList: fn topmost(&self) -> Option<&WindowRecord>
window_list.rs: struct WindowList
window_record.rs: struct WindowRecord
window_record.rs: struct WindowRecord.application_identifier: String
window_record.rs: struct WindowRecord.identifier: WindowIdentifier
window_record.rs: struct WindowRecord.state: WindowState
window_record.rs: struct WindowRecord.title: String
window_state.rs: enum WindowState { Normal, Maximized, Minimized, Fullscreen }
```
