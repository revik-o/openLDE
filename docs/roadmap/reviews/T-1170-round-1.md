approve

Reviewed by claude-opus-5-5 on 2026-12-22 against `git diff main...HEAD` (head 9d4e3842).

- `scripts/check`: green (tests 95 s).
- Acceptance 1: `crates/theme/tests/desktop_tokens.rs::desktop_background_has_a_value_for_each_scheme` runs without `#[ignore]` and passes: light `#eef1f5`, dark `#1d2129`, `ColourScheme::DEFAULT` gives dark.
- Acceptance 2: `scenario_steps_parse_from_toml` expects `theme = "dark"`; the four scenario files and the README say `dark`.
- Acceptance 3, rerun by the reviewer: `scripts/nightly` (QEMU `-smp 1`, scenarios one after another) exited 0.
  `tests/scenarios/output/open_terminal/terminal.png` shows the dark title bar on the dark
  `#1d2129` desktop.

| Scenario | Result | Exit | Seconds |
| --- | --- | --- | --- |
| boot_only | passed | 0 | 8.9 |
| boot_to_background | passed | 0 | 14.1 |
| open_terminal | passed | 0 | 18.3 |
| type_in_terminal | passed | 0 | 18.3 |

follow-up:
1. crates/end_to_end_testing/src/scenario_runner.rs:62 is not among the brief's "Files that may change". It is the single call site of `check_step`, so it has to pass the theme, and the change is one argument. The lead may add the file to the brief so the record is accurate.
2. crates/theme/src/desktop_tokens.rs:3-4 repeats `LIGHT_BACKGROUND` and `DARK_BACKGROUND` from crates/theme/src/title_bar_tokens.rs:12,20 byte for byte. The brief asks for the title bar's values, and the two tokens may diverge with the wallpaper (M2). But docs/architecture/crates/theme.md says "the desktop and the title bars share one surface colour", which reads as one colour. Either the page should say the values only happen to be equal today, or one shared surface constant should feed both tokens.
3. crates/end_to_end_testing/src/expectation_check.rs:8-14: no host-side test covers the `dark` branch or the unsupported theme error. Only the VM run checks dark, and nothing checks the error. Add a test (test author) that resolves `background` for `light`, `dark` and an unknown name, for example through `run_scenario` with a fake guest report if one exists.
