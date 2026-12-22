# M1 architecture review against the decision records (T-1065)

Read on 2026-12-22 against main at b3099b86. Every record in `docs/decisions/` was read fully and
checked against the code it names, by reading and `grep`; nothing was run but `scripts/check` at
the end. Paths are relative to the repository root.

Summary: 54 records. 45 kept, 1 violated (ADR-0029, fixed by T-1170, not merged yet), 1 violated
in a small way (ADR-0013), 2 superseded, 5 not yet.

| Record | Mark | Evidence |
| --- | --- | --- |
| ADR-0001 project name | kept | Packages are `openlde_<directory>` (`Cargo.toml:14-24`), the session binary is `openlde` (`crates/session/Cargo.toml:10-12`). The `xdg-desktop-portal-openlde` binary (`crates/portal_backend/Cargo.toml:10-12`) is still there; ADR-0034 removes it in T-2038 (M2). |
| ADR-0002 licence and REUSE | kept | GPL-3.0-only in `Cargo.toml:9`, `reuse lint` and `cargo deny` in `scripts/check:32-33`. The `app-refs/` part is superseded by ADR-0017. |
| ADR-0003 one process, three firewalls | kept | Compositor on its own calloop thread (`crates/compositor/src/compositor.rs:78-85`), services on tokio (`crates/session/src/services_runtime.rs:5`), shell painting inside `PanicBoundary` (`crates/shell_interface/src/panic_boundary.rs:27`, used at `crates/compositor/src/title_bar_worker.rs:56`, `shadow_textures.rs:46`), `panic = "unwind"` kept by `tools/code_style_check/src/lint_table_rule.rs:22-30`. `unsafe_code` is `deny`, not `forbid`, as amended by ADR-0054. |
| ADR-0004 Smithay git pin | kept | `Cargo.toml` pins rev `57e6972…`, `deny.toml:49` allows the source, `Cargo.lock:1904-1906` resolves it. The M1 upgrade is T-1066 (todo). |
| ADR-0005 shell UI as textures | kept | `shell_interface` exposes painted buffers only (`ShellImage`, `PaintedImage`), painted with tiny-skia and cosmic-text and uploaded by the compositor (`crates/compositor/src/title_bars.rs`). No iced yet; the spike is M2. |
| ADR-0006 toolchain pin | kept | `rust-toolchain.toml` 1.98.0 with rustfmt and clippy; `edition = "2024"`, `rust-version = "1.98"` (`Cargo.toml:6-7`). |
| ADR-0007 code rule enforcement | kept | Lint table in `Cargo.toml` `[workspace.lints]`, limits in `clippy.toml`, the rules in `tools/code_style_check/src/*_rule.rs`, the lock against `required_lints.toml` in `lint_table_rule.rs`. |
| ADR-0008 duplicate detection | kept | `scripts/check_duplicates:4-5`: jscpd 4.3.0, 50 tokens, `--exitCode 1`; cargo-dupes `--min-lines 4 --exclude-tests --max-exact 0 --max-near 0`. |
| ADR-0009 Google vendor through agy | kept | `.agents/roles.toml` candidates use `agy:<model>`; one hook script `.agents/hooks/run_hook`. Which vendors may run is decided outside the record, see "Across records" 3. |
| ADR-0010 model roster | kept | The nine models in `.agents/roles.toml:3-52` are the record's roster; the vendor comes from the id (`scripts/run_role:53`). See "Across records" 3. |
| ADR-0011 harness in Python | kept | `run_role`, `guard_role_result`, `sync_agent_adapters`, `check_agent_tools`, `test_guards`, `check_roadmap` and `.agents/hooks/run_hook` start with `#!/usr/bin/env python3`; `scripts/check` is bash; `shell_comment_rule.rs` forbids `#` comments. |
| ADR-0012 guard outcomes | kept | `scripts/guard_role_result:105-112` returns integrity (2) or process failure; `scripts/run_role:253-310` moves an integrity failure to `rescue/<time>-<role>` and resets. |
| ADR-0013 test layout | violated | `crates/compositor/src/test_clients.rs` (declared `#[cfg(test)] mod test_clients;` at `crates/compositor/src/lib.rs:95-96`, used by two `tests.rs` modules) and the test-only accessor at `crates/compositor/src/pointer_cursor.rs:58-61` are test code outside the three path patterns (`scripts/guard_role_result:13`), so an implementer may edit them and the guard does not see them. Proposed task below (T-A). |
| ADR-0014 background role runs | kept | `scripts/run_role:373-374` (`--background`, `--wait` up to nine minutes), "still running" at `:360`. |
| ADR-0015 milestone 0 branch | kept | Historical; main carries one squash commit per task since (`cbbb6c4d T-1172: …`, `be398594 T-1171: …`). |
| ADR-0016 crate boundaries | kept | Every `openlde_*` dependency in `crates/*/Cargo.toml` is an edge of `tools/code_style_check/allowed_dependencies.toml`. The `session → portal_backend` edge was added by ADR-0034 and is not used yet. The Q-0090 edge is missing, see "Across records" 2. |
| ADR-0017 design exports licence | kept | `REUSE.toml:9-12` declares `app-refs/**` CC-BY-SA-4.0 with `precedence = "override"`; `LICENSES/CC-BY-SA-4.0.txt` exists. |
| ADR-0018 agents on the workstation | kept | `.agents/hooks/run_hook:168-191` refuses force pushes, history rewriting and `sudo`; `guard_role_result` runs after every role. |
| ADR-0019 ignored acceptance tests | kept | `scripts/check_roadmap:95-108` fails a `done` task whose id is still in an `ignore`; no `ignore = "T-…"` is left on main (`git grep`). |
| ADR-0020 title bars and decoration modes | kept | Server-side by default and on `unset_mode`, client choice honoured (`crates/compositor/src/decoration_handler.rs:14-30`); guarded by `crates/compositor/tests/decorations.rs:69,115,122` and `fullscreen.rs:45`. The sizes are superseded by ADR-0028. |
| ADR-0021 bundled Inter | superseded | By ADR-0031; no Inter file is left in `assets/` or the code. |
| ADR-0022 dock auto hide | not yet | M2 (T-2049, T-2050). No M1 code reserves dock space: nothing outside `window_management` builds a `ReservedEdges`. |
| ADR-0023 short stable-run window | kept | `stable_run` builder field (`crates/session/src/services_runtime.rs:18`, `supervisor.rs:24,95`); the test sets 200 ms (`crates/session/tests/services_runtime.rs:56`). |
| ADR-0024 toplevel destroyed before its surface | kept | `crates/compositor/tests/window_list_integration.rs:164` destroys the toplevel only; the surface case is `destroyed_surface_leaves_the_window_list` (`:208`). |
| ADR-0025 crash report test with the default hook | kept | The child process clears `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE` (`crates/session/tests/crash_report.rs:83`). |
| ADR-0026 test sockets in the runtime directory | kept | `crates/end_to_end_testing/src/runtime_directory.rs:9`; the Mesa cache is disabled in `end_to_end_testing/src/nested_session.rs:43` and `compositor/tests/host_environment/mod.rs:9`. The remaining `CARGO_TARGET_TMPDIR` uses are buffer files, not sockets. |
| ADR-0027 exit polling checks once more | kept | One helper, `crates/end_to_end_testing/src/process_waiting.rs:10`, with the runtime directory helper beside it; `crates/session/tests/runtime_directory_support/mod.rs` only wraps it. |
| ADR-0028 macOS title bar metrics | kept | `crates/theme/src/title_bar_tokens.rs:3-10`: 28 px bar, 12 px buttons 20 px apart, 6 px glyphs with 1.0 stroke, 13 px weight 500. The radius is amended by ADR-0032. |
| ADR-0029 dark default | violated | `ColourScheme::DEFAULT` is `Dark` (`crates/theme/src/colour_scheme.rs:8`) and the compositor uses it, but the session clears the screen with `TitleBarTokens::for_scheme(ColourScheme::Light)` (`crates/session/src/background_colour.rs:4`), against "nothing else hard-codes a scheme". The fix is T-1170 (todo, running in parallel). |
| ADR-0030 Spotlight | not yet | M2 (T-2052 to T-2055). The arithmetic that landed (T-2051) has the record's operators, parentheses, decimals and unary minus (`crates/shell_interface/src/arithmetic_token.rs:29-46`). |
| ADR-0031 Noto Sans | kept | `crates/shell_interface/src/shell_fonts.rs:6-11` embeds only the two bundled Noto Sans files; `assets/fonts/noto-sans/` has both with `.license` files. |
| ADR-0032 5 px corners | kept | `CORNER_RADIUS = 5` (`title_bar_tokens.rs:8`); `crates/compositor/tests/window_corners.rs:123` (rounded), `:139` (maximized square), `:174` (client-side not clipped). |
| ADR-0033 gesture transitions | not yet | M3. The pure model that landed early (T-3033) matches: half step and 0.25 widths per second over 100 ms (`crates/window_management/src/swipe_drag.rs:12-14`), a spring (`spring.rs`). Nothing in the compositor or input drives gestures yet. |
| ADR-0034 everything in one process | not yet | M2 (T-2038, T-2039). `crates/portal_backend/src/main.rs` is still a stub binary and the session does not use the crate, which the record expects until T-2038. |
| ADR-0035 window shadows | kept | Token values match (`crates/theme/src/shadow_tokens.rs:6-37`); nine-patch painted once and cached (`crates/compositor/src/shadow_textures.rs:40-46`); `window_shadows.rs:84` (focused larger), `:124` (client margins), `:224` (covering windows), `:244` (no trail). |
| ADR-0036 rubber band and show desktop | not yet | M3. The landed model matches: knee 0.10, soft range 0.15, limit 0.25 with `tanh` (`crates/window_management/src/rubber_band.rs:1-31`); 40 px strip (`show_desktop_layout.rs:4`). |
| ADR-0037 corner test moves | kept | `maximized_window_corners_are_square` is in `window_corners.rs:139` and enabled; `nested_resize.rs:20` allows `HOST_CORNER_PIXELS = 8`. |
| ADR-0038 shadow test moves | kept | `window_shadows.rs:224` belongs to T-1033 (done); render tests open inset windows (`crates/compositor/tests/render_windows_support/mod.rs:13-25`). |
| ADR-0039 shared test deadlines | kept | `EXIT_DEADLINE` and `OPEN_WINDOW_DEADLINE` in `crates/end_to_end_testing/src/deadlines.rs:3-4`; the withdrawal test bound is 1150 ms (`crates/session/tests/environment_withdrawal.rs:15`). |
| ADR-0040 visible-state unit test | kept | `crates/compositor/src/visible_state/tests.rs:99`. |
| ADR-0041 shake to find the pointer | kept | Detector thresholds match (`crates/input/src/reversal_log.rs:6-14`, `stroke_tracker.rs:7`); 120 ms spring (`crates/compositor/src/cursor_enlargement.rs:7`); `crates/compositor/tests/cursor_shake.rs`. Points 6 and 7 (key twin, configuration switch) are T-3039 (M3). |
| ADR-0042 failed flush not testable | kept | The note is on `docs/architecture/crates/compositor.md:157`; `Cargo.lock:2469-2470` still has wayland-backend 0.3.17. |
| ADR-0043 largest mode, automatic scale | kept | `crates/compositor/src/preferred_mode.rs:5-26` (largest, fastest, preferred breaks ties, 1280x720 at 60 Hz when empty); the next mode is tried on refusal (`drm_screen.rs:69-85`); `crates/window_management/src/automatic_scale.rs:8-13`; tests `drm_modes.rs:41-77`, `window_management/tests/automatic_scale.rs:27`. The VM lights 5120x2160 at scale 2 (journal 2026-12-22, T-1062 review). |
| ADR-0044 remap test forgets the mode | kept | `decorations.rs:212` calls `forget_configured_mode` (`decoration_client_support/mod.rs`). |
| ADR-0045 titled snapshot is active | kept | `active` defaults to false (`crates/shell_interface/src/title_bar_layout.rs:10-11`); test `crates/shell_interface/tests/title_bar_text.rs:110`. |
| ADR-0046 nested motion during a scale change | kept | The backend reads the host's real scale on resize (`crates/compositor/src/nested_backend.rs:106`); the upstream fix is T-1135 (M2). |
| ADR-0047 six broken pipe lines | superseded | By ADR-0051; the limit is 7 (`crates/session/tests/nested_session.rs:19`). |
| ADR-0048 hotplug may wait | kept | Forced probe `get_connector(handle, true)` (`crates/compositor/src/drm_connectors.rs:56`) on change events; tests `crates/compositor/tests/drm_hotplug.rs`. |
| ADR-0049 cursor callbacks follow the pointer output | kept | `crates/compositor/src/surface_outputs.rs:45,90` (`pointer_output`); test in `crates/compositor/tests/cursor_outputs.rs`. |
| ADR-0050 wm_capabilities list what works | kept | `[Maximize, Fullscreen]` (`crates/compositor/src/compositor_state.rs:166`), minimize waits for T-1030 (blocked, M2); test `xdg_toplevels.rs:183`. |
| ADR-0051 flush error as seventh line | kept | `calloop-wayland-source` with `log` (`crates/session/Cargo.toml:17`); limit 7 and the level assertion in `crates/session/tests/nested_session.rs:19,160`. |
| ADR-0052 covering shadow test probes inside the output | kept | `crates/compositor/tests/window_shadows.rs:224`, enabled. |
| ADR-0053 fullscreen edge coverage | kept | `crates/compositor/tests/fullscreen_scaled.rs:47`. |
| ADR-0054 one unsafe module | kept | The only `unsafe` in `crates/` and `tools/` is `crates/compositor/src/capture/shm_copy.rs:80-91`, after the placement check; `unsafe_code = "deny"` in `Cargo.toml` and `tools/code_style_check/required_lints.toml:2`. |

## Proposed task

T-A: "Test-only compositor helpers live where the guards see them". Crate: compositor. Files:
`crates/compositor/src/test_clients.rs` (moves to a `tests.rs` path, for example
`crates/compositor/src/test_clients/tests.rs` or into the two `tests.rs` modules that use it),
`crates/compositor/src/pointer_cursor.rs`, `crates/compositor/src/lib.rs`,
`crates/compositor/src/visible_state/tests.rs` (test author). Acceptance test:
`grep -rn -A1 '#\[cfg(test)\]' crates/*/src` shows only `mod tests;` lines, and every unit test
still passes.

## Across records

1. ADR-0029 against the lead's answer of 2026-12-22 to the T-1059 question
   (`docs/state/QUESTIONS.md:2127`, point 2): it told the session to clear with
   `ColourScheme::Light`, which is the violation above. T-1170 reverses it; once it merges,
   ADR-0029 is kept.
2. Q-0090 (`docs/state/QUESTIONS.md:2129-2140`) was answered A by the human: `openlde_theme` may be
   a dependency of `openlde_end_to_end_testing`. `tools/code_style_check/allowed_dependencies.toml`
   still lists only `openlde_configuration` for it, and the T-1170 brief
   (`docs/roadmap/briefs/T-1170.md:46`) still says Q-0090 is waiting on the human, so
   `crates/end_to_end_testing/src/expectation_check.rs:5` keeps a copy of `#eef1f5`. Proposed: the
   lead adds the edge (approved by Q-0090) and files a task "The scenario check reads the desktop
   background from the theme" (crate end_to_end_testing; files `expectation_check.rs`, its
   `Cargo.toml`, the crate page; acceptance: `scenario_file.rs` or a unit test checks that
   `"background"` for `dark` equals `DesktopTokens::for_scheme(ColourScheme::Dark).background()`),
   and ADR-0016 gets an amendment line.
3. ADR-0009 and ADR-0010 describe a three-vendor roster. The vendor policy actually in force is
   in Q-0028 (`QUESTIONS.md:888`, Claude for every role), Q-0059 (`:1404`, Gemini allowed while
   Claude was limited) and the human's direction of 2026-12-20, which is only in
   `docs/state/journal/2026-12-20.md:5` (Claude only, no Codex, no agy). It is applied through the
   untracked `.tools/vendor_limits.json`, while `.agents/roles.toml:9,21,27,46` still list `agy` or
   `codex` first for some roles. Proposed: a record "Roles run on Claude models only" that
   supersedes the vendor parts of ADR-0009 and ADR-0010 and says whether `roles.toml` changes
   (it is not protected; `scripts/run_role` is).
4. Record statuses that no longer say what amended them: ADR-0001 (portal binary, ADR-0034),
   ADR-0003 (`forbid` became `deny`, ADR-0054), ADR-0016 (the `session → portal_backend` edge,
   ADR-0034; the `[allowed_for_tests]` table of `allowed_dependencies.toml` is in no record),
   ADR-0020 (sizes, ADR-0028) and ADR-0047 (superseded by ADR-0051). The status line of each
   should name its successor.
5. `docs/decisions/README.md` is stale: ADR-0021's row does not say superseded (line 496),
   ADR-0024 is listed before ADR-0022 (lines 497-498), and ADR-0052, ADR-0053 and ADR-0054 have no
   row.
6. ADR-0030 measures Spotlight's key-to-frame budget "by the performance probe (T-1063)", but
   T-1063 (done) logs time to first frame, frame times and memory only
   (`crates/session/src/performance_probe.rs`). T-2054 should own that measurement.
7. ADR-0005 leaves the toolkit to the M2 spike, but M1 already paints title bars, shadows and
   text with the spike's "own kit" (tiny-skia, cosmic-text: `crates/shell_interface/Cargo.toml:12,17`).
   No conflict yet; the spike should count this code as already written for that side.

Rules of `AGENTS.md` that the tools do not enforce and the code breaks (reviewer bar):

- Mission, "the compositor thread never waits": `CursorImages::load`
  (`crates/compositor/src/cursor_images.rs:37-41,110`) reads the cursor theme from disk while
  the compositor state is built (`crates/compositor/src/compositor_state.rs:162`), on the thread
  that then runs the loop. It happens once, before any client connects, so it delays startup only.
  Proposed: say so on the compositor crate page next to ADR-0048's exception, or load the theme
  before the compositor thread starts; no task unless the performance probe shows it.
- Test code outside the test paths (ADR-0013, and `expect` outside a test file):
  `crates/compositor/src/test_clients.rs:12-17`, `crates/compositor/src/pointer_cursor.rs:58-61`;
  task T-A above.
