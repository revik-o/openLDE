approve

follow-up:
1. Merging into main: resolve docs/state/CURRENT.md and the journal by hand if main moved again; the source merged cleanly at 27e348af.

Checked:
- Round 1 item 1 is resolved (54ddb1ce). `ScreenBounds::stretch` (crates/compositor/src/screen_bounds.rs:38) is exactly native size over rounded size, applied about the area's top-left corner, with no margin. At scale 2 (3840x2160) and at 1.25 (1920x1080) the ratio is exactly 1, so `RescaleRenderElement` is the identity and a 1:1 buffer is neither resampled nor cut. At 2.25 the ratio is 1920/1919 horizontally and 1 vertically: the rounding loses one column, and the stretch moves no pixel by more than that one column, so pointer hits and popups, which use the unstretched geometry, stay within one physical pixel of the drawing. Cropping removes only what lies past the output. The crate page says the same, and round 1's follow-up 1 is gone with the margin.
- The test change (7deefc28) matches ADR-0053 exactly: in `uncovered_edge` (crates/compositor/tests/fullscreen_support/native_pixels.rs:60) a sample counts as uncovered only when it is `BLACK` or `BACKGROUND`, instead of when it differs from the window colour. The other changes are the assertion message, the removed `WINDOW_COLOUR` import and `BACKGROUND` made public in small_fullscreen.rs. The sampled points and the other two tests are untouched, and no other assertion changed. The headless compositor's default clear colour is black (`Compositor::background_colour`), so an uncovered pixel in this test shows as `BLACK` and is still caught. In round 1, column 1919 at 2.25 on the pre-T-1145 code was (0, 0, 0, 255), which this filter still reports, so test 1 still fails there.
- No drawing-side compensation for pixman's edge blend remains, as ADR-0053 decides.
- Tests 2 and 3 are unchanged since round 1, where both failed on the pre-T-1145 code and passed on the branch.

Checks (pinned to cores 10-11, nice 19):
- `scripts/check`: green. Stages: tools, format, style, clippy, tests (167 s), guards, roadmap, adapters, duplicates, licences, dependencies, smoke.
- `cargo test -p openlde_compositor --test fullscreen_scaled --test fullscreen --test fullscreen_hotplug --test output_scale`: 3, 13, 6 and 2 passed, no failures, no reruns.
