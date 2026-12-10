approve

follow-up:
1. crates/compositor/src/title_bar_actions.rs:17: `part_at` converts the location to a physical pixel again although `hit_at` (crates/compositor/src/pointer_handling.rs:176) already holds that pixel; passing it in keeps one conversion for content and title bar.
2. crates/compositor/src/corner_mask.rs:108 and crates/shell_interface/src/title_bar_painter.rs:70: no test pins the brief's note that the painter and `CornerMask::coverage` agree on the fully transparent corner pixels. The reviewer checked it by hand: in all three approved title bar snapshots exactly (0, 0), (1, 0) and (0, 1) of each top corner have alpha 0, and `coverage` is 0 for exactly those pixels at radius 5 and scale 1. A test that compares the two would catch a change to either side.
3. crates/shell_interface/src/title_bar_painter.rs:70: the bar is painted in logical pixels and stretched at fractional scales, so its faint corner edge can differ from the hit-test mask by about a physical pixel (documented on the crate page). Painting the bar at the output scale would make the two agree at every scale.
4. docs/state/QUESTIONS.md Q-0054 (which pixel "(2, 2) in" means) is unanswered; the tests follow option A (inset 1, the partly covered diagonal pixel), which matches the brief's reason. The lead should record the answer.
