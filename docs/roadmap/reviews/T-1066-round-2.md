changes required:
1. rust-toolchain.toml:2 breaks the brief's goal ("the newest stable Rust") and acceptance test 3 (the journal's "Rust 1.98.0 → the new version" line): the channel is still `1.98.0`, not stable `1.100.1`. The block belongs to the lead. The file and `tools/code_style_check/` (three `clippy::map_unwrap_or` errors on 1.100.1) are in `.agents/protected_paths`, and the 2026-12-23 "T-1066: the toolchain move needs two protected paths" question in docs/state/QUESTIONS.md has no answer yet. With option A, the implementer then runs `scripts/check` on 1.100.1, does a second `cargo update`, adds the journal's Rust line and reruns `scripts/nightly`. With option B, the lead removes the Rust line from acceptance test 3 and the toolchain goal from the brief, and this item and item 2 go away.
2. docs/decisions/ADR-0006-toolchain-pin.md has no dated "Pin moved" line, which the brief's file list expects. It depends on item 1.

What is done and verified in round 2:
- Smithay `57e69728` → `907cdaa7` in Cargo.toml and Cargo.lock. `PINNED_SOURCE` in crates/compositor/tests/stack_pin.rs follows it; the brief now lists that file (lead's answer A). No source change was needed.
- `cargo update` is complete for Rust 1.98: `cargo update --dry-run --verbose` locks 0 packages. Only four dependencies stay behind latest, all on semver-incompatible releases: ra-ap-rustc_lexer 0.192, syn 3, tiny-skia 0.12, walkdir 3.
- docs/decisions/ADR-0004-smithay-git-pin.md has its "Pin moved" line.
- The journal lists the Smithay move with the upstream commits that touch APIs we use, and every package that moved in Cargo.lock.
- `scripts/check` run by the reviewer on e15a5852, 2026-12-23: green (tools, format, style, clippy, tests 90 s, guards, roadmap, adapters, duplicates, licences, dependencies, smoke).
- target/nightly/2026-12-23/report.md: all four scenarios passed on Rust 1.98.0 with the new Smithay and crates (boot_only 26.1 s, boot_to_background 12.5 s, open_terminal 15.1 s, type_in_terminal 15.4 s).

follow-up:
1. target/nightly/2026-12-23/report.md:4 records the commit as `fc51b832-dirty`, so the run does not name the exact tree it tested. The rerun after the toolchain move should start from a clean, committed tree.
2. docs/state/journal/2026-12-23.md: Cargo 1.100 reports unused dependencies: `openlde_configuration` in application_launch, input, system_services and window_management, `openlde_theme` in portal_backend, and the workspace entries `openlde_session` and `openlde_portal_backend`. Those manifests are outside this brief. If the toolchain moves, either list them in the brief or file a separate cleanup task.
