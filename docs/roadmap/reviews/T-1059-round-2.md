approve

follow-up:
1. crates/end_to_end_testing/src/guest_session.rs:108 (round 1 follow-up 2, still open): `signal` removes the child from `processes` before waiting, so a process that ignores the signal is no longer killed by `stop_all`. Harmless in the VM, because the host ends the machine.
2. crates/end_to_end_testing/src/guest_observation.rs:44 (round 1 follow-up 3, still open): `console_active` reads the keyboard mode (`kbd_mode`), not the VT display mode (`KDGETMODE`) that the brief names ("whether the VT is back in text mode").
3. crates/end_to_end_testing/src/expectation_check.rs:5 (round 1 follow-up 4, still open): repeats the light background `#eef1f5`; read the token once the human allows `openlde_theme` for this crate (lead answer (1), filed separately).
4. crates/session/src/background_colour.rs:4: the session clears the output with the title bar background token, as the lead's answer prescribes. When `openlde_theme` gains a desktop background token, the session and the scenario check should both move to it.

## Round 1 changes

1. Acceptance test 3: resolved within the widened scope (lead answer, 2026-12-22). `crates/session/src/background_colour.rs` passes `TitleBarTokens::for_scheme(ColourScheme::Light).background()` to `Compositor::builder().background_colour(...)`. ADR-0043 stays: `modes_in_order` is unchanged, and both scenarios now declare the frame the largest mode gives, `output = { width = 2560, height = 1080, scale = 2.0 }` and `frame_size = "2560x1080"`. The implementer's mode list on the crate page shows that no `xres`/`yres` makes 1280x800 the largest mode. The test author moved the expected values in `scenario_steps_parse_from_toml` to match, because that test reads the scenario file. The test count did not change.
2. Partial results: `guest_agent.rs:41-43` writes `results.toml.partial` and renames it to `results.toml`. A rename is atomic on the share, so the host never reads an empty or half-written report. `~tester/.bash_profile` keys on `results.toml`, so a leftover `.partial` does not block a rerun.

Round 1 follow-up 1 is fixed: `machine_wait.rs:27-35` breaks out of the loop when `try_wait` fails, and `kill` and `wait` always run after it.

## Reviewer runs (2026-12-22, -smp 1)

scripts/check: green (tools, format, style, clippy, tests 232 s, guards, roadmap, adapters, duplicates, licences, dependencies, smoke).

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
ok       expect frame_uniform_colour
ok       expect frame_size
ok       signal SIGTERM to openlde
ok       expect process_exit_code
ok       expect console_active
exit 0
```

The guest's `results.toml` lists `completed_steps = 9` and the observations `#eef1f5`, `2560x1080`, exit code `0` and `console_active = true`. virtiofsd log lines are left out.
