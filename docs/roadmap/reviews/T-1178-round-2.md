approve

follow-up:
1. docs/state/journal/2026-12-22.md:271: the round 2 implementer entry names the logs of acceptance 3 instead of pasting the three summary tables the brief asks for; the reviewer pasted them below, so nothing is lost.

Verification: `scripts/check` green on 92768746 (target/review/check-round-2.log, tests 90 s). Round 1 change 1 is met: `tests/scenarios/type_in_terminal.toml` now expects `frame_uniform_colour = "mixed"` with `within_milliseconds = 15000` between `process_running:foot` and `type_text`, exactly the lead's answer A in QUESTIONS.md, and no other test changed since round 1 (`git diff 9baf8070..HEAD -- crates/end_to_end_testing/tests tests/scenarios` shows only that step). Follow-up 1 is fixed: `GuestSession::observe_until` (guest_session.rs:121) records a failed capture's error text as the observation and keeps retrying until the deadline, so a stale frame can no longer pass; `capture_for` keeps the function within the limits. Follow-up 2 is fixed: the crate page says the runner does not pass resolved values and what a resolve error costs; the `public-interface` block is unchanged because no `pub` item changed.

Acceptance 3, three `scripts/nightly` passes on 3e85270b (the later commits touch only roadmap and state files). Pass 2 ran beside `nice -n 19 scripts/check` (target/check/check_under_load.log, green, ended 00:01:52 UTC after about 110 s; the nightly log was written at 00:00:55 UTC, so its scenarios ran while the check's 92 s test phase ran).

Pass 1 (target/check/nightly_r2_1.log):

| Scenario | Result | Exit | Seconds |
| --- | --- | --- | --- |
| boot_only | passed | 0 | 9.9 |
| boot_to_background | passed | 0 | 13.3 |
| open_terminal | passed | 0 | 15.4 |
| type_in_terminal | passed | 0 | 15.8 |

Pass 2, under load (target/check/nightly_pass_2.log):

| Scenario | Result | Exit | Seconds |
| --- | --- | --- | --- |
| boot_only | passed | 0 | 7.2 |
| boot_to_background | passed | 0 | 13.4 |
| open_terminal | passed | 0 | 16.1 |
| type_in_terminal | passed | 0 | 15.4 |

Pass 3 (target/check/nightly_pass_3.log):

| Scenario | Result | Exit | Seconds |
| --- | --- | --- | --- |
| boot_only | passed | 0 | 6.4 |
| boot_to_background | passed | 0 | 13.3 |
| open_terminal | passed | 0 | 15.2 |
| type_in_terminal | passed | 0 | 15.2 |
