changes required:
1. Brief acceptance test 3 fails: `scripts/run_vm_scenario boot_to_background` exits 1 (reviewer run below). The runner and agent do their part; the two failures come from outside this brief's file list, as Q-2026-12-22 in docs/state/QUESTIONS.md says, and I confirmed both: `crates/session/src/main.rs:118` builds `Compositor` without `background_colour`, so it stays at the builder default `[0, 0, 0, 255]` (`crates/compositor/src/compositor.rs:55`), and `crates/compositor/src/preferred_mode.rs:21` ranks modes by area before `preferred`, so virtio-gpu's 2560x1080 beats the 1280x800 mode QEMU prefers. Lead: answer that question by widening the scope (session background token, preferred mode first) or by splitting those fixes into prerequisite tasks; the acceptance test stays as it is unless a decision record changes it.
2. crates/end_to_end_testing/src/guest_agent.rs:41 together with crates/end_to_end_testing/src/machine_wait.rs:12 and crates/end_to_end_testing/src/guest_report.rs:13-18 break the brief clause "read the guest's results file from the output share and evaluate the expectations". `write` creates `results.toml` empty and fills it in a second virtiofs request. Every `GuestReport` field has `#[serde(default)]`, so an empty or half-written file parses. The host polls every 200 ms. If a poll falls between the create and the write, the host takes a report with `completed_steps = 0` and no observations, kills QEMU and prints `not run` for every step (exit 1). This happens on any run of either scenario, so the acceptance test becomes flaky. Fix: write the report under a temporary name in the output directory and `rename` it to `results.toml`. Alternatively the host accepts only a report that carries an explicit end marker; making `completed_steps` required is not enough, because a write cut off after that line still parses.

follow-up:
1. crates/end_to_end_testing/src/machine_wait.rs:27: `machine.try_wait()?` returns early without the `kill`/`wait` below it, so QEMU keeps running if `try_wait` ever fails.
2. crates/end_to_end_testing/src/guest_session.rs:108: `signal` removes the child from `processes` before waiting. A process that ignores the signal for 20 s is no longer killed by `stop_all`. Harmless in the VM, because the host ends the machine anyway.
3. crates/end_to_end_testing/src/guest_observation.rs:44: `console_active` reads the keyboard mode (`kbd_mode`), not the VT display mode (`KDGETMODE`) that the brief names ("whether the VT is back in text mode"). The two move together under logind, but a compositor that restores only one of them would pass.
4. crates/end_to_end_testing/src/expectation_check.rs:5 repeats the `openlde_theme` light background `#eef1f5`, because `allowed_dependencies.toml` does not allow the dependency (question 1 of the same entry). Once the human answers, read the token itself.
5. tests/scenarios/README.md is in the brief's file list but unchanged: the guard hook blocks implementer edits under `tests/`. The lead applies the text from the crate page's "Scenario files and the virtual machine runner" section.

## Reviewer runs (2026-12-22, -smp 1, image not rebuilt)

scripts/check: green (tools, format, style, clippy, tests 204 s, guards, roadmap, adapters, duplicates, licences, dependencies, smoke).

Acceptance tests 1 and 2 pass inside scripts/check. Both build on the real `tests/scenarios/boot_to_background.toml` and the real parser, with no stubs. The line the second test expects, 15, is the line of `action = "teleport"`.

`scripts/run_vm_scenario boot_only`:

```text
ok       expect guest_device_exists
ok       expect guest_device_exists
ok       expect active_session_user
ok       expect active_session_seat
exit 0
```

`scripts/run_vm_scenario boot_to_background`:

```text
ok       expect active_session_seat
ok       launch openlde
ok       wait 5000 ms
ok       capture background
FAILED   expect frame_uniform_colour: expected "#eef1f5", actual "#000000"
FAILED   expect frame_size: expected "1280x800", actual "2560x1080"
ok       signal SIGTERM to openlde
ok       expect process_exit_code
ok       expect console_active
exit 1
```

virtiofsd log lines are left out. Both daemons reported "Client disconnected, shutting down" on each run, and nothing kept running afterwards.
