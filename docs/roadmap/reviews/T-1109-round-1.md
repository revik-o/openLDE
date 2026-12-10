approve

follow-up:
1. crates/compositor/tests/window_corners.rs:221: `pointer_just_inside_the_curve_still_reaches_the_window` samples 5 px in along the diagonal, as the brief says, but with a 5 px radius that pixel lies outside the corner's radius square. A hit test that cut away the whole 5 by 5 square would still pass it. Another sample on the arc, such as (2, 2), which `CornerMask::coverage` covers partly, would pin down the rule that a partly covered pixel still belongs to the window.
2. crates/compositor/src/pointer_handling.rs:187: the title bar's rounded top corners are transparent on screen, but `part_at` still treats them as the title bar, so a pointer there focuses and raises that window instead of reaching the one below. The brief covers only the bottom corners, and the implementer's journal entry mentions it too.
3. crates/compositor/src/pointer_handling.rs:181: when T-1029 adds maximizing, the square content area has to reach hit testing as well as rendering. The brief requires maximized and fullscreen windows to be square in both. Today the `WindowLayer::Surface` content decides for both, so T-1029 should change that content rather than `CornerMask::covers`.
