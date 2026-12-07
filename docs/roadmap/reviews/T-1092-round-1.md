approve

follow-up:
1. crates/compositor/src/pointer_handling.rs:160: `refresh_pointer_focus` calls `follow_title_bar_hover` even when it has just called `move_pointer`, which already ends with that call, so a focus change hit tests the bar twice; KISS, a no-op second comparison, not reachable as wrong behaviour.
2. crates/compositor/tests/title_bar_actions.rs:149: the brief's goal names windows that open or close under a resting pointer, but the acceptance test only grows and shrinks one window; the code path (`refresh_pointer_focus` after every client dispatch) covers both, a test for a window that opens over and then closes from under a resting pointer would pin it.
