approve

Checked and in order:
- `scripts/check` green (reviewer run, 2026-12-22 round 2).
- Round 1 item 1 is void: the lead corrected the brief (scale 2.0 was right; the VM lights
  5120x2160, where ADR-0043 gives scale 2) and restored the scenario files, `scenario_file.rs`
  and tests/scenarios/README.md from main; `git diff main...HEAD` no longer touches them.
- Acceptance 1: `scenario_steps_parse_from_toml` expects `scale(2.0)`, the four
  tests/scenarios/*.toml declare `scale = 2.0`, unchanged from main.
- Acceptance 2: guest_session.rs has not changed since round 1 (only commit 5dae09a0), so the
  round 1 reviewer run of `scripts/nightly` (exit 0, all four scenarios passed) still covers it.
- Acceptance 3, by reading crates/end_to_end_testing/src/guest_session.rs: `signal` takes the
  child with `get_mut` and removes it only after `wait_for_exit` returns a status; on the 20 s
  deadline or an error from the kill or the wait it stays in `processes`, so `stop_all` kills
  and reaps it. `capture` takes the pid of `processes["openlde"]` and fails with "capture needs
  a running openlde"; `last_process_identifier` is gone. No public item changed.
- Crate page (docs/architecture/crates/end_to_end_testing.md:281-283): capture, signal and the
  `kbd_mode` caveat describe the code; the scale sentence now carries the ADR-0043 arithmetic
  and matches the scenario files.
