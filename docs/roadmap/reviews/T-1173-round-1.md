approve

follow-up:
1. scripts/nightly:80 copies any `<name>.partial/` it finds after an exit 2, but the runner (crates/end_to_end_testing/src/scenario_runner.rs:79-82) can return exit 2 before `prepare_output` clears that folder: a scenario file that no longer parses, or a missing `vmlinuz`/`initrd`. How it is reached: a run hangs (exit 2, `.partial/` left behind), then the scenario is edited into invalid TOML and nightly runs again. The new `partial/` then holds the earlier run's logs, which is the same harm the brief's note rules out for the last good output. Fix: remove `<name>.partial/` before the run, or copy it only when it is newer than the run's start.
2. docs/testing/nightly.md:37 says `partial/` "is absent when the guest never started". That is not true when QEMU itself fails, for example `egl: no drm render node available`. `prepare_output` has already created an empty `.partial/` by then, so each scenario gets an empty `partial/` and the report points at it. Either the doc sentence or the copy rule (skip an empty folder) should change.
3. tests/scenarios/open_terminal.toml and tests/scenarios/type_in_terminal.toml fail with exit 1 under host load. During this review, the first of three `scripts/nightly` runs on the real scenarios had `type_in_terminal` fail with `output_file:typed_word.txt: expected "uinput", actual "missing"`; that run overlapped the stop hook's `scripts/check`. The second run had `open_terminal` fail with `frame_uniform_colour: expected "mixed", actual "#1d2129"` while another pipeline loaded the host (15-minute load average 16.8). The third run passed all four. The journal at docs/state/journal/2026-12-22.md:187 records the same 3 s wait flake. No task covers it yet.

## Evidence

- Diff: `scripts/nightly` (+10/-1) and `docs/testing/nightly.md`, the only two files the brief lists, plus state files. `<name>.partial/` is copied only when the exit status is 2. The last good output is copied only for exit 0 or 1, as before. The report's failure section adds a pointer line when `partial/` exists. No comments, full names, short functions.
- `scripts/check`: green before the hand runs. A second run after them, on a quiet host, was green too (tests 196 s, every stage ok). The stop hook's red run (`environment_withdrawal` timing tests) overlapped a QEMU nightly on the same core; the tree had no source change.
- Acceptance test 1: `scripts/nightly --scenarios target/review-T-1173-scenarios` used three scenarios. `passes` was boot_only's first two expectations. `fails` expected session user `nobody`. `hangs` launched openlde and waited 600 s, past the runner's 240 s deadline. The run ended `nightly exit 1`:

  ```text
  | fails | failed | 1 | 7.0 |
  | hangs | infrastructure failure | 2 | 240.8 |
  | passes | passed | 0 | 6.3 |
  ### hangs (infrastructure failure)
  see runner.log
  Guest logs of the unfinished run: `hangs/partial/`
  ```

  The folder `target/nightly/custom/2026-12-22-212807/` holds `hangs/partial/openlde.log` (32 lines), `hangs/partial/scenario_guest.log` and `hangs/runner.log`. `diff -r` against the runner's `output/hangs.partial` is empty. `fails/` and `passes/` have `results.toml`, `runner.log` and `scenario_guest.log`, and no `partial/`.
- Acceptance test 2: the default `scripts/nightly` ran three times. The first two runs ended with exit 1, from the load flake in follow-up 3; that path is untouched by this diff. The third run, on a quiet host, ended `nightly exit 0`:

  ```text
  | boot_only | passed | 0 | 6.9 |
  | boot_to_background | passed | 0 | 13.7 |
  | open_terminal | passed | 0 | 17.7 |
  | type_in_terminal | passed | 0 | 17.6 |
  ```

  It made no `partial/` folder under `target/nightly/2026-12-22/`.
