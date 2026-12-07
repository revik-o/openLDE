approve

follow-up:
1. crates/theme/src/dock_metrics.rs:13 breaks rule 4 (DRY) and the brief's goal ("instead of numbers typed in place"): `corner_radius: 12` repeats `radius/md`; `MetricToken::RadiusMedium.logical_pixels()` is a `const fn` and can supply it. Reached only when the design export changes `radius/md`, and acceptance test 2 still catches the dock drifting from the SVG, so it does not block.
2. crates/theme/src/title_bar_tokens.rs:8 breaks rule 4 (DRY): `CORNER_RADIUS: u32 = 12` is also `radius/md` and should come from `MetricToken::RadiusMedium` now that the token exists. Outside this brief's scope.
3. docs/architecture/crates/theme.md:40 breaks rule 10's intent: the `public-interface` block holds the same lines as `--print-interface theme`, but the `dock_metrics.rs` lines sit between the `lib.rs` lines instead of in the printed order. Content is current and `scripts/check` is green; paste the printed block verbatim next time the page changes.
