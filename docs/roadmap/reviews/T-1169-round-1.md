changes required:
1. docs/architecture/crates/end_to_end_testing.md:283 breaks the Definition of done (crate page
   current) and the brief's goal ("the scenarios declare the scale ADR-0043 gives their output"):
   the sentence still reads "the scenarios declare `output = { width = 2560, height = 1080,
   scale = 2.0 }`", which this change made false; the four scenario files and
   tests/scenarios/README.md now say `scale = 1.0`. Rewrite the sentence: the compositor lights
   5120x2160 at scale 2, so the frame is 2560x1080; the scenarios declare that frame with the
   scale ADR-0043 gives it, `output = { width = 2560, height = 1080, scale = 1.0 }`, and
   `frame_size = "2560x1080"`. Only that sentence changes.

Checked and in order:
- `scripts/check` green (reviewer run, 2026-12-22).
- Acceptance 1: `scenario_steps_parse_from_toml` expects `scale(1.0)`, and the four
  tests/scenarios/*.toml declare it.
- Acceptance 2: reviewer reran `scripts/nightly`, exit 0:

  | Scenario | Result | Exit | Seconds |
  | --- | --- | --- | --- |
  | boot_only | passed | 0 | 8.3 |
  | boot_to_background | passed | 0 | 13.5 |
  | open_terminal | passed | 0 | 18.6 |
  | type_in_terminal | passed | 0 | 18.8 |

- Acceptance 3, by reading guest_session.rs: `signal` now uses `get_mut`; the child leaves
  `processes` only after `wait_for_exit` returns a status. On the deadline, or on an error from
  the kill or the wait, it stays there for `stop_all`, which kills it and reaps it. `capture`
  uses the pid of `processes["openlde"]` and fails with "capture needs a running openlde"; the
  `last_process_identifier` field is gone.
- The crate page documents the `kbd_mode` caveat as the brief asks.
- tests/scenarios/README.md is outside the file list, but its one-line change keeps it
  consistent with the scenario files, so it is accepted.
